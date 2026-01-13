use std::fs;
use std::os::windows::fs::{symlink_dir, symlink_file};

pub fn symlinkactionwin32(from: &str, to: &str) {
    match fs::metadata(from) {
        Ok(meta) => {
            if meta.is_file() {
                symlink_file(from, to).unwrap();
            } else if meta.is_dir() {
                symlink_dir(from, to).unwrap();
            }
        }
        Err(e) => println!("{e}"),
    }
}
