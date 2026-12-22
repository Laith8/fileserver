use crate::search::lexer::Token;

use std::iter::Peekable;

use std::vec::IntoIter;

#[derive(Debug)]
pub enum Expr {
    Term(String),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
}

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let tokens = tokens.into_iter().peekable();
        Parser { tokens }
    }

    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    fn consume(&mut self) -> Option<Token> {
        self.tokens.next()
    }

    pub fn parse(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut expressions = vec![self.parse_and()?];

        while self.peek() == Some(&Token::Or) {
            self.consume();
            expressions.push(self.parse_and()?);
        }

        Ok(if expressions.len() == 1 {
            expressions.pop().unwrap()
        } else {
            Expr::Or(expressions)
        })
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut expressions = vec![self.parse_not()?];

        while matches!(
            self.peek(),
            Some(Token::Word(_))
                | Some(Token::LeftParen)
                | Some(Token::Not)
        ) {
            expressions.push(self.parse_not()?);
        }

        Ok(if expressions.len() == 1 {
            expressions.pop().unwrap()
        } else {
            Expr::And(expressions)
        })
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Not) => {
                self.consume();

                let expr = self.parse_not()?;

                Ok(Expr::Not(Box::new(expr)))
            }

            _ => self.parse_term(),
        }
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        match self.consume() {
            Some(Token::Word(word)) => Ok(Expr::Term(word)),

            Some(Token::LeftParen) => {
                let expr = self.parse_or()?;

                match self.consume() {
                    Some(Token::RightParen) => Ok(expr),
                    _ => Err("Expected closing parenthesis".into()),
                }
            }

            _ => Err("Expected search term".into()),
        }
    }
}
