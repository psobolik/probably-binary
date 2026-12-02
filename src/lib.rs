//! # probably_binary
//!
//! Identifies a path as a directory, text file, or other.
//!
//! Text files are further identified as binary or text using a very simple heuristic.
//!
//! ### Example
//! ```rust,no_run
//! use std::path::Path;
//! use probably_binary::{EntryType, FileType};
//!
//! let path = Path::new(".");
//! let entry_type = probably_binary::entry_type(path);
//! assert_eq!(entry_type.unwrap(), EntryType::Directory);
//! ```

use std::fs::File;
use std::io;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum FileType {
    Text,
    Binary,
}

#[derive(Debug, PartialEq)]
pub enum EntryType {
    Directory,
    File(FileType),
    Other,
}

pub fn entry_type(path: &Path) -> io::Result<EntryType> {
    let metadata = path.metadata()?;
    if metadata.is_dir() {
        Ok(EntryType::Directory)
    } else if metadata.is_file() {
        Ok(EntryType::File(guess_file_type(path, metadata.len())?))
    } else {
        Ok(EntryType::Other)
    }
}

const fn is_probably_binary(c: &u8) -> bool {
    matches!(c, b'\0'..=b'\x07' | b'\x0e'..=b'\x1f' | b'\x7F')
}

fn guess_file_type(path: &Path, len: u64) -> io::Result<FileType> {
    let mut f = File::open(path)?;
    let mut bucket = [0; 256];

    // Check the first 256 bytes
    let i = f.read(&mut bucket)?;
    let file_type = if bucket.iter().take(i).any(is_probably_binary) {
        FileType::Binary
    } else {
        FileType::Text
    };
    // If the first part looks to be binary, assume the whole file is binary
    if file_type == FileType::Binary {
        return Ok(FileType::Binary);
    }
    // If we've checked the entire file, assume we know what it is
    if len <= 256 {
        return Ok(FileType::Text);
    }

    // If the first 256 bytes look like text, check the last 256 bytes as well
    f.seek(SeekFrom::End(-256))?;
    let i = f.read(&mut bucket)?;
    if bucket.iter().take(i).any(is_probably_binary) {
        Ok(FileType::Binary)
    } else {
        Ok(FileType::Text)
    }
}

#[test]
fn directory_is_directory() {
    let path = Path::new(".");
    let entry_type = entry_type(path);
    assert_eq!(entry_type.unwrap(), EntryType::Directory);
}

#[test]
fn text_is_text() {
    let path = Path::new("./TestFiles/lib.rs");
    let entry_type = entry_type(path);
    assert_eq!(entry_type.unwrap(), EntryType::File(FileType::Text));
}

#[test]
fn binary_is_binary() {
    let path = Path::new("./TestFiles/probably_binary.exe");
    let entry_type = entry_type(path);
    assert_eq!(entry_type.unwrap(), EntryType::File(FileType::Binary));
}
