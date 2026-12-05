use std::{fs, path::Path};

use sha2::{Digest, Sha256};
use tokio::{io::{self, AsyncWriteExt}, net::TcpStream};

use crate::{Browseable, File, protocol::{Message, send}, sort_files_by_name};

pub struct Server {
    pub base_path: String,
}

impl Default for Server {
    fn default() -> Self {
        Server {
            base_path: format!("{}/tmp", std::env::current_dir().unwrap().to_string_lossy()),
        }
    }
}

impl Server {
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

    pub async fn send_file_to_client(mut socket: &mut TcpStream, path: &str) -> io::Result<()> {
        let bytes = tokio::fs::read(path.to_string()).await?;
        let hash = hex::encode(Sha256::digest(&bytes));
        let size = bytes.len() as u64;
        
        let message = Message::FileSend {
            path: path.to_string(),
            hash,
            destination: None,
            size,
        };
        send(&mut socket, &message).await?;
        socket.write_all(&bytes).await?;
        socket.flush().await?;
        Ok(())
    }
}

impl Browseable for Server {
    fn get_files_from(&self, path: &str) -> io::Result<Vec<File>> {
        let target_path = if path.is_empty() {
            self.base_path.clone()
        } else {
            format!("{}/{}", self.base_path, path)
        };

        let canonicalized = fs::canonicalize(&target_path)
            .map(|buf| buf.as_path().to_string_lossy().to_string())
            .map_err(|_| io::Error::new(io::ErrorKind::PermissionDenied, "Access to the specified path is denied or file does not exist"))?;

        if !canonicalized.starts_with(self.base_path.as_str()) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Access to the specified path is denied or file does not exist",
            ));
        }

        let mut result: Vec<File> = fs::read_dir(&canonicalized)?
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
                    path: format!("/{}", relative),
                    is_client: false,
                    is_pseudo: false,
                }
            })
            .collect();

        result.sort_by(sort_files_by_name);

        let dir = Path::new(&canonicalized);
        if dir.parent().is_some() && dir.parent().unwrap().starts_with(&self.base_path) {
            let relative = canonicalized
                .strip_prefix(&self.base_path)
                .unwrap_or(&canonicalized)
                .to_string();

            result.insert(
                0,
                File::pseudo_from_dir(&format!("{relative}/.."), false),
            );
        }

        Ok(result)
    }
}
