use dirs::state_dir;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

pub fn get_history_path() -> io::Result<PathBuf> {
    let mut dir =
        state_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No state dir"))?;
    dir.push("rush");
    std::fs::create_dir_all(&dir)?;
    dir.push("history");
    Ok(dir)
}

pub fn load_history(max: usize) -> io::Result<Vec<String>> {
    let path = get_history_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(path)?;
    let mut lines = BufReader::new(file)
        .lines()
        .collect::<io::Result<Vec<_>>>()?;

    if lines.len() > max {
        lines = lines.split_off(lines.len() - max);
    }

    Ok(lines)
}

pub fn append_history(cmd: &str) -> io::Result<()> {
    if cmd.trim().is_empty() {
        return Ok(());
    }

    let path = get_history_path()?;
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;

    writeln!(file, "{cmd}")?;
    Ok(())
}

pub struct History {
    entries: Vec<String>,
    cursor: usize,
    scratch: String,
}

impl History {
    pub fn new(entries: Vec<String>) -> Self {
        let cursor = entries.len();
        Self {
            entries,
            cursor,
            scratch: String::new(),
        }
    }

    pub fn reset_cursor(&mut self) {
        self.cursor = self.entries.len();
        self.scratch.clear();
    }

    pub fn push(&mut self, cmd: String) {
        if !cmd.trim().is_empty() {
            if self.entries.last().map_or(true, |l| l != &cmd) {
                self.entries.push(cmd);
            }
        }
        self.reset_cursor();
    }

    pub fn up(&mut self, current: &str) -> Option<String> {
        if self.entries.is_empty() {
            return None;
        }

        if self.cursor == self.entries.len() {
            self.scratch = current.to_string();
        }

        if self.cursor > 0 {
            self.cursor -= 1;
        }

        Some(self.entries[self.cursor].clone())
    }

    pub fn down(&mut self) -> Option<String> {
        if self.cursor < self.entries.len() {
            self.cursor += 1;
        }

        if self.cursor == self.entries.len() {
            return Some(self.scratch.clone());
        }

        Some(self.entries[self.cursor].clone())
    }
}
