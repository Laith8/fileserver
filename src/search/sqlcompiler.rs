use crate::search::parser::Expr;

pub fn compile_sql(expr: &Expr, params: &mut Vec<String>) -> String {
    match expr {
        Expr::Term(term) => {
            params.push(format!("%{}%", term));
            format!("path LIKE {:?}", params.pop().unwrap())
        }

        Expr::And(expressions) => {
            let parts: Vec<_> = expressions
                .iter()
                .map(|e| compile_sql(e, params))
                .collect();

            format!("({})", parts.join(" AND "))
        }

        Expr::Or(expressions) => {
            let parts: Vec<_> = expressions
                .iter()
                .map(|e| compile_sql(e, params))
                .collect();

            format!("({})", parts.join(" OR "))
        }

        Expr::Not(expression) => {
            format!("NOT ({})", compile_sql(expression, params))
        }
    }
}