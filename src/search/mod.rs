use rusqlite::Connection;

use crate::{db::get_nodes_where, scanner::Node};

mod lexer;
mod parser;
mod sqlcompiler;

pub fn search(query: String, conn: &Connection) -> Result<Vec<Node>, String> {
    let tokenized = lexer::tokenize(query.as_ref());
    let mut parser = parser::Parser::new(tokenized);
    let parsed = parser.parse()?;
    let mut params = Vec::new();
    let where_clause = sqlcompiler::compile_sql(&parsed, &mut params);
    get_nodes_where(conn, where_clause).map_err(|_| "Error reading nodes from db".into())
}
