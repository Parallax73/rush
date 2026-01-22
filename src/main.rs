use dirs::state_dir;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use termios::*;

fn main() -> io::Result<()> {
    let stdin_fd = 0;
    let mut term = Termios::from_fd(stdin_fd).unwrap();
    let original = term.clone();

    term.c_lflag &= !(ICANON | ECHO);
    tcsetattr(stdin_fd, TCSANOW, &term).unwrap();

    loop {
        input_loop()?;
    }

    let _ = original;
}

fn input_loop() -> io::Result<()> {
    let mut buffer = String::new();
    let mut bytes = [0u8; 3];

    loop {
        let n = io::stdin().read(&mut bytes)?;

        if n == 1 {
            let b = bytes[0];

            match b {
                b'\n' => {
                    println!();
                    append_to_history(buffer.trim_end())?;
                    break;
                }
                3 => {
                    println!("\n^C");
                    std::process::exit(0);
                }
                _ => {
                    print!("{}", b as char);
                    io::stdout().flush()?;
                    buffer.push(b as char);
                }
            }
        } else if n == 3 && bytes[0] == 27 && bytes[1] == 91 {
            match bytes[2] {
                65 => println!("\n[UP ARROW]"),
                66 => println!("\n[DOWN ARROW]"),
                67 => println!("\n[RIGHT ARROW]"),
                68 => println!("\n[LEFT ARROW]"),
                _ => {}
            }
        }

        bytes = [0; 3];
    }

    Ok(())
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

    if lines.len() > 50 {
        let start = lines.len() - 50;
        let mut file = File::create(&history_file)?;
        for l in &lines[start..] {
            writeln!(file, "{}", l)?;
        }
    }

    Ok(())
}
