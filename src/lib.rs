use std::{
    error::Error,
    path::{Path, PathBuf},
};

use rusqlite::Connection;

use argp::FromArgs;

mod db;
mod scanner;
mod search;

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

    /// find
    #[argp(option, short = 'f')]
    find: Option<String>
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

            db::init_db(&mut conn).unwrap_or_else(|e| {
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

            if let Some(query) = args.find {
                match search::search(query, &conn) {
                    Ok(v) => println!("{v:#?}"),
                    Err(e) => println!("Failed to read db: {e}")
                }
            }
        }
    }
}

fn index_and_save_all(
    mut conn: &mut Connection,
    nodes: &[impl AsRef<Path>],
) -> Result<(), Box<dyn Error>> {
    let mut nodes_to_insert = Vec::new();

    for node in nodes {
        scanner::walk_tree(node, &mut nodes_to_insert)?;
    }

    db::bulk_insert(&mut conn, nodes_to_insert)?;

    Ok(())
}
