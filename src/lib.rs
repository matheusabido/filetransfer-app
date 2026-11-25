use std::{cmp::Ordering, path::PathBuf};

#[derive(Debug, Clone)]
pub struct File {
    pub path: PathBuf,
    pub is_dir: bool,
}

pub trait Browseable {
    fn get_files_from(path: &str) -> Result<Vec<File>, Box<dyn std::error::Error>>;
}

pub fn sort_files_by_name(a: &File, b: &File) -> Ordering {
    if a.is_dir != b.is_dir {
        b.is_dir.cmp(&a.is_dir)
    } else {
        a.path.cmp(&b.path)
    }
}

#[cfg(feature = "gui")]
pub mod client;
