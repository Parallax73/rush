use crate::tokenizer::TokenType;
use std::env;
use std::process::Command;
use termios::*;

pub fn execute(tokens: Vec<TokenType>, original_term: &Termios) {
    let mut iterator = tokens.iter();

    let command_name = match iterator.next() {
        Some(TokenType::Command(name)) => name,
        _ => return,
    };

    let mut args = Vec::new();
    for token in iterator {
        match token {
            TokenType::Argument(arg) => args.push(arg),
            _ => break,
        }
    }

    match command_name.as_str() {
        "cd" => {

            let home = dirs::home_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "/".to_string());


            let target = match args.get(0).map(|s| s.as_str()) {
                None => home,
                Some("~") => home,
                Some(path) => {
                    if path.starts_with("~/") {
                        path.replacen("~", &home, 1)
                    } else {
                        path.to_string()
                    }
                }
            };

            if let Err(e) = env::set_current_dir(target) {
                eprintln!("cd: {}", e);
            }
        }
        "exit" => {
            let _ = tcsetattr(0, TCSANOW, original_term);
            std::process::exit(0);
        }
        _ => {
            tcsetattr(0, TCSANOW, original_term).unwrap();

            let result = Command::new(command_name).args(&args).spawn();

            match result {
                Ok(mut child) => {
                    let _ = child.wait();
                }
                Err(e) => eprintln!("rush: command not found: {}", e),
            }

            let mut raw = original_term.clone();
            raw.c_lflag &= !(ICANON | ECHO);
            tcsetattr(0, TCSANOW, &raw).unwrap();
        }
    }
}
