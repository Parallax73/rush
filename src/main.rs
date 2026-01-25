mod executor;
mod history;
mod tokenizer;

use executor::execute;
use history::{append_history, load_history, History};
use std::env;
use std::io::{self, Read, Write};
use std::os::unix::io::RawFd;
use termios::{tcsetattr, Termios, ECHO, ICANON, TCSANOW};
use tokenizer::Lexer;

struct RawModeGuard {
    fd: RawFd,
    original: Termios,
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = tcsetattr(self.fd, TCSANOW, &self.original);
    }
}

fn main() -> io::Result<()> {
    let stdin_fd: RawFd = 0;
    let term = Termios::from_fd(stdin_fd)?;

    let _guard = RawModeGuard {
        fd: stdin_fd,
        original: term.clone(),
    };

    let mut raw = term.clone();
    raw.c_lflag &= !(ICANON | ECHO);
    tcsetattr(stdin_fd, TCSANOW, &raw)?;

    let history_entries = load_history(100)?;
    let mut history = History::new(history_entries);

    loop {
        if !input_loop(&term, &mut history)? {
            break;
        }
    }

    Ok(())
}

fn redraw_line(buf: &[u8]) -> io::Result<()> {
    print!("\r\x1b[2K");
    print_prompt()?;
    io::stdout().write_all(buf)?;
    io::stdout().flush()
}

fn input_loop(original_term: &Termios, history: &mut History) -> io::Result<bool> {
    print_prompt()?;
    let mut buffer: Vec<u8> = Vec::new();
    let mut input_buf = [0u8; 4];

    loop {
        let n = io::stdin().read(&mut input_buf)?;
        if n == 0 {
            return Ok(false);
        }

        let slice = &input_buf[..n];

        match slice {
            [b'\n', ..] | [b'\r', ..] => {
                println!();
                if let Ok(cmd) = String::from_utf8(buffer.clone()) {
                    let trimmed = cmd.trim_end();
                    if !trimmed.is_empty() {
                        append_history(trimmed)?;
                        history.push(trimmed.to_string());

                        let mut lexer = Lexer::new(trimmed);
                        let tokens = lexer.tokenize();
                        execute(tokens, original_term);
                    }
                }
                history.reset_cursor();
                return Ok(true);
            }
            [3, ..] => {
                println!("^C");
                history.reset_cursor();
                return Ok(false);
            }
            [127, ..] | [8, ..] => {
                if !buffer.is_empty() {
                    buffer.pop();
                    redraw_line(&buffer)?;
                }
            }
            [27, 91, 65, ..] => {
                if let Some(cmd) = history.up(&String::from_utf8_lossy(&buffer)) {
                    buffer = cmd.into_bytes();
                    redraw_line(&buffer)?;
                }
            }
            [27, 91, 66, ..] => {
                if let Some(cmd) = history.down() {
                    buffer = cmd.into_bytes();
                    redraw_line(&buffer)?;
                }
            }
            _ => {
                for &b in slice {
                    if b >= 32 {
                        buffer.push(b);
                        io::stdout().write_all(&[b])?;
                    }
                }
                io::stdout().flush()?;
            }
        }
    }
}

fn print_prompt() -> io::Result<()> {
    let user = env::var("USER").unwrap_or_else(|_| "user".to_string());
    let cwd = env::current_dir()?;
    let path = cwd.to_string_lossy().to_string();

    let display_path = if let Some(home) = dirs::home_dir() {
        let home_str = home.to_string_lossy().to_string();
        if path.starts_with(&home_str) {
            path.replacen(&home_str, "~", 1)
        } else {
            path
        }
    } else {
        path
    };

    print!(
        "\r\x1b[32m{}\x1b[0m \x1b[34m{}\x1b[0m > ",
        user, display_path
    );
    io::stdout().flush()?;
    Ok(())
}
