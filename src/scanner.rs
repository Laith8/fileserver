use std::fs;
use std::io;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum NodeType {
    File = 0,
    Directory = 1,
    Symlink = 2,
    BlockDevice = 3,
    CharDevice = 4,
    Fifo = 5,
    Socket = 6,
    Other = 7,
}

impl TryFrom<i64> for NodeType {
    type Error = ();

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::File),
            1 => Ok(Self::Directory),
            2 => Ok(Self::Symlink),
            3 => Ok(Self::BlockDevice),
            4 => Ok(Self::CharDevice),
            5 => Ok(Self::Fifo),
            6 => Ok(Self::Socket),
            7 => Ok(Self::Other),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: Option<i64>,
    pub path: PathBuf,
    pub modified_at: i64,
    pub size: u64,
    pub inode: u64,
    pub node_type: NodeType,
    pub symlink_target: Option<i64>,
}

pub type PendingSymlink = (PathBuf, PathBuf);

pub fn walk_tree(
    directory: &impl AsRef<Path>,
    nodes: &mut Vec<Node>,
    symlinks: &mut Vec<PendingSymlink>,
) -> io::Result<()> {
    let path = directory.as_ref().to_path_buf();

    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(());
        }
        Err(e) => return Err(e),
    };

    let file_type = metadata.file_type();

    let node_type = if file_type.is_symlink() {
        NodeType::Symlink
    } else if file_type.is_dir() {
        NodeType::Directory
    } else if file_type.is_file() {
        NodeType::File
    } else if file_type.is_block_device() {
        NodeType::BlockDevice
    } else if file_type.is_char_device() {
        NodeType::CharDevice
    } else if file_type.is_fifo() {
        NodeType::Fifo
    } else if file_type.is_socket() {
        NodeType::Socket
    } else {
        NodeType::Other
    };

    if node_type == NodeType::Symlink {
        if let Ok(target) = fs::read_link(&path) {
            let target = if target.is_absolute() {
                target
            } else {
                path.parent().unwrap_or(Path::new("")).join(target)
            };

            symlinks.push((path.clone(), target));
        }
    }

    nodes.push(Node {
        id: None,
        path: path.clone(),
        modified_at: metadata.mtime(),
        size: metadata.size(),
        inode: metadata.ino(),
        node_type,
        symlink_target: None,
    });

    // Only traverse actual directories.
    if node_type != NodeType::Directory {
        return Ok(());
    }

    let dir = fs::read_dir(&path)?;

    for entry in dir {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("Failed to read directory entry: {e}");
                continue;
            }
        };

        if let Err(e) = walk_tree(&entry.path(), nodes, symlinks) {
            eprintln!("Failed to scan {}: {e}", entry.path().display());
        }
    }

    Ok(())
}
