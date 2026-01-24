mod tokenizer;

use dirs::state_dir;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::io::RawFd;
use std::path::PathBuf;
use termios::*;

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
    let stdin_fd = 0;
    let term = Termios::from_fd(stdin_fd)?;
    let _guard = RawModeGuard {
        fd: stdin_fd,
        original: term,
    };

    let mut raw = term;
    raw.c_lflag &= !(ICANON | ECHO);
    tcsetattr(stdin_fd, TCSANOW, &raw)?;

    loop {
        if !input_loop()? {
            break;
        }
    }

    Ok(())
}

fn input_loop() -> io::Result<bool> {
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
                if let Ok(cmd) = String::from_utf8(buffer) {
                    let trimmed = cmd.trim_end();
                    if !trimmed.is_empty() {
                        append_to_history(trimmed)?;
                    }
                }
                return Ok(true);
            }
            [3, ..] => {
                println!("^C");
                return Ok(false);
            }
            [127, ..] | [8, ..] => {
                if !buffer.is_empty() {
                    buffer.pop();
                    print!("\x08 \x08");
                    io::stdout().flush()?;
                }
            }
            [27, 91, 65, ..] => println!("\n[UP ARROW]"),
            [27, 91, 66, ..] => println!("\n[DOWN ARROW]"),
            [27, 91, 67, ..] => println!("\n[RIGHT ARROW]"),
            [27, 91, 68, ..] => println!("\n[LEFT ARROW]"),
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

fn history_path() -> io::Result<PathBuf> {
    let mut dir =
        state_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No state dir"))?;
    dir.push("rush");
    std::fs::create_dir_all(&dir)?;
    dir.push("history");
    Ok(dir)
}

fn append_to_history(cmd: &str) -> io::Result<()> {
    let history_file = history_path()?;

    {
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&history_file)?;
        writeln!(file, "{}", cmd)?;
    }

    let file = File::open(&history_file)?;
    let lines: Vec<String> = BufReader::new(file).lines().flatten().collect();

    if lines.len() > 100 {
        let start = lines.len() - 50;
        let mut file = File::create(&history_file)?;
        for l in &lines[start..] {
            writeln!(file, "{}", l)?;
        }
    }

    Ok(())
}
