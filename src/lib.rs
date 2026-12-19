use std::{
    error::Error,
    path::{Path, PathBuf},
};

use rusqlite::Connection;

use crate::db::{bulk_insert, init_db};

use argp::FromArgs;

pub mod db;

pub mod scanner;

fn exit() -> ! {
    std::process::exit(1);
}

#[derive(FromArgs)]
/// App args
pub struct Args {
    /// daemon/cli mode
    #[argp(switch, short = 'd')]
    daemon: bool,

    /// path to sqlite file(with name)
    #[argp(option, default = "String::from(\"fileserver.db\")")]
    db_path: String,

    /// index the directory provided?
    #[argp(switch, short = 'i')]
    index: bool,

    /// run db in memory
    #[argp(switch, short = 'm')]
    run_in_memory: bool,

    /// folder(-s) to index
    #[argp(positional)]
    nodes_to_index: Vec<PathBuf>,
}

pub fn run_with_args(args: Args) {
    let conn = match args.run_in_memory {
        true => Connection::open_in_memory(),
        false => Connection::open(args.db_path),
    };

    match args.daemon {
        true => unimplemented!("No daemon support yet"),
        false => {
            let mut conn = conn.unwrap_or_else(|e| {
                eprintln!("Failed to open database connection: {e}");
                exit();
            });

            init_db(&mut conn).unwrap_or_else(|e| {
                eprintln!("Failed to initialize database: {e}");
                exit();
            });

            if args.index {
                if args.nodes_to_index.len() == 0 {
                    eprintln!("Provided index directive without directories");
                    exit();
                }
                index_and_save_all(&mut conn, &args.nodes_to_index).unwrap_or_else(|e| {
                    eprintln!("Failed to index fs: {e}");
                    exit();
                })
            }
        }
    }
}

fn index_and_save_all(
    mut conn: &mut Connection,
    nodes: &[impl AsRef<Path>],
) -> Result<(), Box<dyn Error>> {
    let mut node_list = Vec::new();
    let mut temp_symlinks = Vec::new();
    for node in nodes {
        scanner::walk_tree(node, &mut node_list, &mut temp_symlinks)?;
    }
    bulk_insert(&mut conn, node_list, temp_symlinks)?;
    Ok(())
}
