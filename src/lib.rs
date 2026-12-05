use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use tokio::io;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    pub is_dir: bool,
    pub is_client: bool,
    pub is_pseudo: bool,
}

impl File {
    pub fn from_dir(path: &str, is_client: bool) -> File {
        File {
            is_client: is_client,
            path: path.to_string(),
            is_dir: true,
            is_pseudo: false,
        }
    }

    pub fn pseudo_from_dir(path: &str, is_client: bool) -> File {
        File {
            is_client: is_client,
            path: path.to_string(),
            is_dir: true,
            is_pseudo: true,
        }
    }
}

pub trait Browseable {
    fn get_files_from(&self, path: &str) -> io::Result<Vec<File>>;
}

pub fn sort_files_by_name(a: &File, b: &File) -> Ordering {
    if a.is_dir != b.is_dir {
        b.is_dir.cmp(&a.is_dir)
    } else {
        a.path.cmp(&b.path)
    }
}

pub mod protocol;

#[cfg(feature = "gui")]
pub mod client;

#[cfg(feature = "server")]
pub mod server;
