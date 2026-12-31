//! FreeMD file logger — Rust side, mirrors the former Electron `logger.js`.
//!
//! Appends leveled entries to `<app_log_dir>/freemd.log`, rotates to
//! `freemd.log.1` once the active file exceeds the size cap. The logger must
//! never panic: a broken log path must not take the app down with it.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_SIZE: u64 = 2 * 1024 * 1024; // 2 MB per active log file

pub struct LogState {
    dir: PathBuf,
    queue: Mutex<Vec<String>>,
}

impl LogState {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self {
            dir,
            queue: Mutex::new(Vec::new()),
        }
    }

    fn file_path(&self) -> PathBuf {
        self.dir.join("freemd.log")
    }

    pub fn log(&self, level: &str, message: &str, stack: Option<&str>) {
        let level = match level.to_uppercase().as_str() {
            "ERROR" => "ERROR",
            "WARN" => "WARN",
            "DEBUG" => "DEBUG",
            _ => "INFO",
        };
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = format!("[{}] [{}] {}{}", ts, level, message, stack.unwrap_or(""));
        if let Ok(mut q) = self.queue.lock() {
            q.push(entry);
        }
        self.flush();
    }

    fn flush(&self) {
        let batch = {
            let mut q = match self.queue.lock() {
                Ok(q) => q,
                Err(_) => return,
            };
            if q.is_empty() {
                return;
            }
            std::mem::take(&mut *q)
        };

        let file = self.file_path();
        if let Ok(meta) = fs::metadata(&file) {
            if meta.len() >= MAX_SIZE {
                let backup = self.dir.join("freemd.log.1");
                let _ = fs::remove_file(&backup);
                let _ = fs::rename(&file, &backup);
            }
        }

        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)
        {
            for line in batch {
                let _ = writeln!(f, "{}", line);
            }
            let _ = f.flush();
        }
    }

    #[allow(dead_code)]
    pub fn log_file(&self) -> PathBuf {
        self.file_path()
    }
}
