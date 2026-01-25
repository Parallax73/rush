#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Command(String),
    Argument(String),
    Pipe,           // |
    And,            // &&
    Or,             // ||
    Semicolon,      // ;
    Background,     // &
    RedirectOut,    // >
    RedirectIn,     // <
    RedirectAppend, // >>
    RedirectErr,    // 2>
    LParen,         // (
    RParen,         // )
    EOL,
}

pub struct Lexer<'a> {
    input: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer { input }
    }

    pub fn tokenize(&mut self) -> Vec<TokenType> {
        let mut tokens = Vec::new();
        let mut chars = self.input.chars().peekable();
        let mut expecting_command = true;

        while let Some(&c) = chars.peek() {
            if c.is_whitespace() {
                chars.next();
                continue;
            }

            match c {
                '|' => {
                    chars.next();
                    if let Some(&'|') = chars.peek() {
                        chars.next();
                        tokens.push(TokenType::Or);
                    } else {
                        tokens.push(TokenType::Pipe);
                    }
                    expecting_command = true;
                }
                ';' => {
                    chars.next();
                    tokens.push(TokenType::Semicolon);
                    expecting_command = true;
                }
                '&' => {
                    chars.next();
                    if let Some(&'&') = chars.peek() {
                        chars.next();
                        tokens.push(TokenType::And);
                    } else {
                        tokens.push(TokenType::Background);
                    }
                    expecting_command = true;
                }
                '>' => {
                    chars.next();
                    if let Some(&'>') = chars.peek() {
                        chars.next();
                        tokens.push(TokenType::RedirectAppend);
                    } else {
                        tokens.push(TokenType::RedirectOut);
                    }
                }
                '<' => {
                    chars.next();
                    tokens.push(TokenType::RedirectIn);
                }
                '(' => {
                    chars.next();
                    tokens.push(TokenType::LParen);
                    expecting_command = true;
                }
                ')' => {
                    chars.next();
                    tokens.push(TokenType::RParen);
                }
                '2' if chars.clone().nth(1) == Some('>') => {
                    chars.next();
                    chars.next();
                    tokens.push(TokenType::RedirectErr);
                }
                _ => {
                    let mut buffer = String::new();
                    while let Some(&next_c) = chars.peek() {
                        if next_c.is_whitespace() || "|&;><()".contains(next_c) {
                            break;
                        }
                        buffer.push(next_c);
                        chars.next();
                    }

                    if expecting_command {
                        tokens.push(TokenType::Command(buffer));
                        expecting_command = false;
                    } else {
                        tokens.push(TokenType::Argument(buffer));
                    }
                }
            }
        }

        tokens.push(TokenType::EOL);
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokenize_str(input: &str) -> Vec<TokenType> {
        let mut lexer = Lexer::new(input);
        lexer.tokenize()
    }

    #[test]
    fn test_simple_command() {
        let tokens = tokenize_str("ls -la");
        assert_eq!(
            tokens,
            vec![
                TokenType::Command("ls".to_string()),
                TokenType::Argument("-la".to_string()),
                TokenType::EOL
            ]
        );
    }

    #[test]
    fn test_pipes_and_logic() {
        let tokens = tokenize_str("ls | grep rust && cargo run");
        assert_eq!(
            tokens,
            vec![
                TokenType::Command("ls".to_string()),
                TokenType::Pipe,
                TokenType::Command("grep".to_string()),
                TokenType::Argument("rust".to_string()),
                TokenType::And,
                TokenType::Command("cargo".to_string()),
                TokenType::Argument("run".to_string()),
                TokenType::EOL
            ]
        );
    }

    #[test]
    fn test_redirection_append() {
        let tokens = tokenize_str("echo hello >> world.txt");
        assert_eq!(
            tokens,
            vec![
                TokenType::Command("echo".to_string()),
                TokenType::Argument("hello".to_string()),
                TokenType::RedirectAppend,
                TokenType::Argument("world.txt".to_string()),
                TokenType::EOL
            ]
        );
    }

    #[test]
    fn test_sticky_symbols() {
        let tokens = tokenize_str("ls|grep");
        assert_eq!(
            tokens,
            vec![
                TokenType::Command("ls".to_string()),
                TokenType::Pipe,
                TokenType::Command("grep".to_string()),
                TokenType::EOL
            ]
        );
    }

    #[test]
    fn test_semicolon_separation() {
        let tokens = tokenize_str("cd ..;ls");
        assert_eq!(
            tokens,
            vec![
                TokenType::Command("cd".to_string()),
                TokenType::Argument("..".to_string()),
                TokenType::Semicolon,
                TokenType::Command("ls".to_string()),
                TokenType::EOL
            ]
        );
    }

    #[test]
    fn test_complex_redirection() {
        let tokens = tokenize_str("ls > out 2> err");
        assert_eq!(
            tokens,
            vec![
                TokenType::Command("ls".to_string()),
                TokenType::RedirectOut,
                TokenType::Argument("out".to_string()),
                TokenType::RedirectErr,
                TokenType::Argument("err".to_string()),
                TokenType::EOL
            ]
        );
    }

    #[test]
    fn test_subshell_and_stderr() {
        let tokens = tokenize_str("(ls 2> err)");
        assert_eq!(
            tokens,
            vec![
                TokenType::LParen,
                TokenType::Command("ls".to_string()),
                TokenType::RedirectErr,
                TokenType::Argument("err".to_string()),
                TokenType::RParen,
                TokenType::EOL
            ]
        );
    }
}
