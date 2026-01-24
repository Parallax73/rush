#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Command(String),
    Argument(String),
    Pipe, // |
    And, // &&
    Or, // ||
    Semicolon, // ;
    Background, // &
    RedirectOut, // >
    RedirectIn, // <
    RedirectAppend, // >>
    RedirectErr, // 2>
    LParen, // (
    RParen, // )

    EOL,
}

pub struct Lexer<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            position: 0,
        }
    }
}
