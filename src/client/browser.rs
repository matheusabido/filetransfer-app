use std::{fs, path::Path};

use crate::{Browseable, File, sort_files_by_name};

pub struct ClientBrowser {}

impl Browseable for ClientBrowser {
    fn get_files_from(&self, path: &str) -> Result<Vec<File>, Box<dyn std::error::Error>> {
        let mut result: Vec<File> = fs::read_dir(path)?
            .filter_map(Result::ok)
            .map(|f| File {
                is_dir: f.file_type().is_ok_and(|f| f.is_dir()),
                path: f.path().to_string_lossy().into(),
            })
            .collect();

        result.sort_by(sort_files_by_name);

        let dir = Path::new(path);
        if dir.parent().is_some() {
            result.insert(
                0,
                File {
                    path: dir.join("..").to_string_lossy().into(),
                    is_dir: true,
                },
            );
        }

        Ok(result)
    }
}

impl Default for ClientBrowser {
    fn default() -> Self {
        ClientBrowser {}
    }
}
