use std::{fs, path::Path};

use crate::{Browseable, File, sort_files_by_name};

pub struct ServerBrowser {
    pub base_path: String,
}

impl Default for ServerBrowser {
    fn default() -> Self {
        ServerBrowser {
            base_path: format!("{}/tmp", std::env::current_dir().unwrap().to_string_lossy()),
        }
    }
}

impl ServerBrowser {
    pub fn init(&self) {
        match fs::exists(self.base_path.clone()) {
            Ok(result) => {
                if !result {
                    if let Err(e) = fs::create_dir_all(&self.base_path.clone()) {
                        eprintln!("Error creating base path: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error checking if base path exists: {}", e);
            }
        }
    }
}

impl Browseable for ServerBrowser {
    fn get_files_from(&self, path: &str) -> Result<Vec<crate::File>, Box<dyn std::error::Error>> {
        let target_path = if path.is_empty() {
            self.base_path.clone()
        } else {
            format!("{}/{}", self.base_path, path)
        };

        println!("Target path: {}", target_path);

        let canonicalized = fs::canonicalize(&target_path)
            .map(|buf| buf.as_path().to_string_lossy().to_string())
            .map_err(|_| {
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "Access to the specified path is denied or file does not exist",
                ))
            })?;

        println!("Canonicalized path: {}", canonicalized);

        if !canonicalized.starts_with(self.base_path.as_str()) {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access to the specified path is denied or file does not exist",
            )));
        }

        let mut result: Vec<File> = fs::read_dir(&target_path)?
            .filter_map(Result::ok)
            .map(|f| {
                let full = f.path();
                let relative = full
                    .strip_prefix(&self.base_path)
                    .unwrap_or(&full)
                    .to_string_lossy()
                    .to_string();
                File {
                    is_dir: f.file_type().is_ok_and(|f| f.is_dir()),
                    path: if relative.is_empty() {
                        "/".to_string()
                    } else {
                        format!("/{}", relative)
                    },
                }
            })
            .collect();

        result.sort_by(sort_files_by_name);

        let dir = Path::new(&target_path);
        if dir.parent().is_some() && dir.parent().unwrap().starts_with(&self.base_path) {
            let parent = dir.parent().unwrap();
            let relative = parent
                .strip_prefix(&self.base_path)
                .unwrap_or(parent)
                .to_string_lossy()
                .to_string();
            result.insert(
                0,
                File {
                    is_dir: true,
                    path: if relative.is_empty() {
                        "/".to_string()
                    } else {
                        format!("/{}", relative)
                    },
                },
            );
        }

        Ok(result)
    }
}
