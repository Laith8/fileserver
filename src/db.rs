use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};

use crate::scanner::{Node, NodeType, PendingSymlink};

use rusqlite::{Connection, Error as SQLError, Result, params, types::Type};

const SCHEMA_VERSION: i64 = 1;

pub fn init_db(conn: &mut Connection) -> Result<()> {
    let transaction = conn.transaction()?;

    let version: i64 = transaction.query_row(
        "PRAGMA user_version",
        [],
        |row| row.get(0),
    )?;

    if version != SCHEMA_VERSION {
        transaction.execute_batch(
            "DROP TABLE IF EXISTS nodes;",
        )?;
    }

    transaction.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS nodes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            path BLOB NOT NULL UNIQUE,
            filename_searchable TEXT NOT NULL,
            extension_searchable TEXT NOT NULL,
            modified_at INTEGER NOT NULL,
            size INTEGER NOT NULL,
            inode INTEGER NOT NULL,
            node_type INTEGER NOT NULL,
            symlink_target INTEGER
        );

        CREATE INDEX IF NOT EXISTS idx_nodes_filename
            ON nodes(filename_searchable);

        CREATE INDEX IF NOT EXISTS idx_nodes_extension
            ON nodes(extension_searchable);

        CREATE INDEX IF NOT EXISTS idx_nodes_inode
            ON nodes(inode);

        CREATE INDEX IF NOT EXISTS idx_nodes_modified
            ON nodes(modified_at);

        CREATE INDEX IF NOT EXISTS idx_nodes_type
            ON nodes(node_type);

        CREATE INDEX IF NOT EXISTS idx_nodes_symlink_target
            ON nodes(symlink_target);
        ",
    )?;

    transaction.execute_batch(
        "PRAGMA user_version = 1;",
    )?;

    transaction.commit()?;

    Ok(())
}

pub fn get_all_nodes(conn: &Connection) -> Result<Vec<Node>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            id,
            path,
            modified_at,
            size,
            inode,
            node_type,
            symlink_target
        FROM nodes
        ",
    )?;

    let nodes = stmt
        .query_map([], |row| {
            let path: Vec<u8> = row.get(1)?;

            let node_type_value: i64 = row.get(5)?;

            let node_type = NodeType::try_from(node_type_value).map_err(|_| {
                SQLError::FromSqlConversionFailure(
                    5,
                    Type::Integer,
                    format!("Unknown node type: {node_type_value}").into(),
                )
            })?;

            let size: i64 = row.get(3)?;
            let inode: i64 = row.get(4)?;

            Ok(Node {
                id: Some(row.get(0)?),
                path: PathBuf::from(OsString::from_vec(path)),
                modified_at: row.get(2)?,
                size: u64::try_from(size).map_err(|e| {
                    SQLError::FromSqlConversionFailure(3, Type::Integer, Box::new(e))
                })?,
                inode: u64::try_from(inode).map_err(|e| {
                    SQLError::FromSqlConversionFailure(4, Type::Integer, Box::new(e))
                })?,
                node_type,
                symlink_target: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<Node>>>()?;

    Ok(nodes)
}

pub fn bulk_insert(
    conn: &mut Connection,
    nodes: Vec<Node>,
    symlinks: Vec<PendingSymlink>,
) -> Result<()> {
    let transaction = conn.transaction()?;

    {
        let mut stmt = transaction.prepare(
            "
            INSERT OR REPLACE INTO nodes (
                path,
                filename_searchable,
                extension_searchable,
                modified_at,
                size,
                inode,
                node_type,
                symlink_target
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)
            ",
        )?;

        for node in nodes {
            let filename = node
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();

            let extension = node
                .path
                .extension()
                .map(|ext| ext.to_string_lossy().into_owned())
                .unwrap_or_default();

            let size = i64::try_from(node.size)
                .map_err(|e| SQLError::ToSqlConversionFailure(Box::new(e)))?;

            let inode = i64::try_from(node.inode)
                .map_err(|e| SQLError::ToSqlConversionFailure(Box::new(e)))?;

            stmt.execute(params![
                node.path.as_os_str().as_bytes(),
                filename,
                extension,
                node.modified_at,
                size,
                inode,
                node.node_type as i64,
            ])?;
        }
    }

    // Resolve symlink targets after all nodes have been inserted.
    {
        let mut stmt = transaction.prepare(
            "
            UPDATE nodes
            SET symlink_target = (
                SELECT target.id
                FROM nodes AS target
                WHERE target.path = ?2
            )
            WHERE path = ?1
            ",
        )?;

        for (link_path, target_path) in symlinks {
            stmt.execute(params![
                link_path.as_os_str().as_bytes(),
                target_path.as_os_str().as_bytes(),
            ])?;
        }
    }

    transaction.commit()?;

    Ok(())
}
