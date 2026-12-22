#[derive(PartialEq)]
pub enum Token {
    Word(String),
    Or,
    Not,
    LeftParen,
    RightParen,
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut buffer = String::new();

    let flush = |buffer: &mut String, tokens: &mut Vec<Token>| {
        if !buffer.is_empty() {
            tokens.push(Token::Word(std::mem::take(buffer)));
        }
    };

    for char in input.chars() {
        match char {
            '|' => {
                flush(&mut buffer, &mut tokens);
                tokens.push(Token::Or);
            }
            '(' => {
                flush(&mut buffer, &mut tokens);
                tokens.push(Token::LeftParen);
            }
            ')' => {
                flush(&mut buffer, &mut tokens);
                tokens.push(Token::RightParen);
            }
            '!' => {
                flush(&mut buffer, &mut tokens);
                tokens.push(Token::Not);
            }
            c if c.is_whitespace() => {
                flush(&mut buffer, &mut tokens);
            }
            c => {
                buffer.push(c);
            }
        }
    }

    flush(&mut buffer, &mut tokens);

    tokens
}
