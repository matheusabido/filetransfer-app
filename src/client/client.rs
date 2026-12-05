use std::{fs, path::Path};

use sha2::{Digest, Sha256};
use tokio::{io::{self, AsyncReadExt, AsyncWriteExt}, net::TcpStream};

use crate::{Browseable, File, protocol::{MAX_FILE_SIZE, Message, read, send}, sort_files_by_name};

#[derive(Default)]
pub struct Client {}

impl Browseable for Client {
    fn get_files_from(&self, path: &str) -> io::Result<Vec<File>> {
        let mut result: Vec<File> = fs::read_dir(path)?
            .filter_map(Result::ok)
            .map(|f| File {
                is_dir: f.file_type().is_ok_and(|f| f.is_dir()),
                path: f.path().to_string_lossy().into(),
                is_client: true,
                is_pseudo: false,
            })
            .collect();

        result.sort_by(sort_files_by_name);

        let dir = Path::new(path);
        if dir.parent().is_some() {
            result.insert(
                0,
                File::pseudo_from_dir(&dir.join("..").to_string_lossy(), true),
            );
        }

        Ok(result)
    }
}

impl Client {
    pub async fn send_file_to_server(file: &File, destination: Option<String>) -> io::Result<()> {
        let bytes = tokio::fs::read(file.path.clone()).await?;
        let hash = hex::encode(Sha256::digest(&bytes));
        let size = bytes.len() as u64;

        let mut socket = TcpStream::connect("127.0.0.1:7777").await?;

        let message = Message::FileSend {
            path: file.path.clone(),
            hash,
            destination,
            size,
        };
        send(&mut socket, &message).await?;
        socket.write_all(&bytes).await?;
        socket.flush().await?;

        let message = read(&mut socket).await?;
        match message {
            Message::Ack { } => return Ok(()),
            Message::Fail { reason } => return Err(io::Error::new(io::ErrorKind::Other, reason)),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid ack message received")),
        }
    }

    pub async fn create_folder_on_server(file_name: String, destination: String) -> io::Result<()> {
        let mut socket = TcpStream::connect("127.0.0.1:7777").await?;

        let message = Message::FolderCreate { path: destination, filename: file_name };
        send(&mut socket, &message).await?;
        socket.flush().await?;

        let message = read(&mut socket).await?;
        match message {
            Message::Ack { } => return Ok(()),
            Message::Fail { reason } => return Err(io::Error::new(io::ErrorKind::Other, reason)),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid ack message received")),
        }
    }

    pub async fn delete_file_from_server(file: &File) -> io::Result<()> {
        let mut socket = TcpStream::connect("127.0.0.1:7777").await?;

        let message = Message::FileDelete { path: file.path.clone() };
        send(&mut socket, &message).await?;
        socket.flush().await?;

        let message = read(&mut socket).await?;
        match message {
            Message::Ack { } => return Ok(()),
            Message::Fail { reason } => return Err(io::Error::new(io::ErrorKind::Other, reason)),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid ack message received")),
        }
    }

    pub async fn delete_file_from_client(file: &File) -> io::Result<()> {
        if !file.is_dir {
            tokio::fs::remove_file(file.path.to_string()).await
        } else {
            tokio::fs::remove_dir(file.path.to_string()).await
        }
    }

    pub fn create_folder_on_client(file_name: String, destination: String) -> io::Result<()> {
        let path = fs::canonicalize(destination.clone())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidFilename, e.to_string()))?;

        if file_name == ".." {
            return Err(io::Error::new(io::ErrorKind::InvalidFilename, format!("invalid filename: {}", file_name)));
        }

        fs::create_dir(path.join(file_name))?;
        Ok(())
    }
    
    pub async fn fetch_files_from_server(path: &str) -> io::Result<Vec<File>> {
        let mut socket = TcpStream::connect("127.0.0.1:7777").await?;
        
        let message_send = Message::ListFiles { path: path.to_string() };
        send(&mut socket, &message_send).await?;
        socket.flush().await?;

        match read(&mut socket).await? {
            Message::Files { items } => {
                return Ok(items);
            }
            Message::Fail { reason } => return Err(io::Error::new(io::ErrorKind::Unsupported, reason)),
            _ => return Err(io::Error::new(io::ErrorKind::Unsupported, "unsupported response to fetch files request"))
        }
    }

    pub async fn copy_file_from_server(path: &str, destination: &str) -> io::Result<()> {
        let mut socket = TcpStream::connect("127.0.0.1:7777").await?;
        
        let message_send = Message::RequestFile { path: path.to_string() };
        send(&mut socket, &message_send).await?;
        socket.flush().await?;

        match read(&mut socket).await? {
            Message::FileSend { path, hash, destination: _, size } => {
                if size >= MAX_FILE_SIZE {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "file send header too large"));
                }

                let mut bytes = vec![0u8; size as usize];
                socket.read_exact(&mut bytes).await?;
                
                let filename = path.rsplit('/').next().unwrap();
                if filename == ".." {
                    return Err(io::Error::new(io::ErrorKind::InvalidFilename, "invalid filename"));
                }

                let calculated_hash = hex::encode(Sha256::digest(&bytes));
                if hash != calculated_hash {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid hash"));
                }

                let path = match fs::canonicalize(&destination) {
                    Ok(canon) => canon.to_string_lossy().to_string(),
                    Err(e) => {
                        return Err(io::Error::new(io::ErrorKind::InvalidFilename, e.to_string()));
                    }
                };

                let mut file = match tokio::fs::File::create_new(format!("{path}/{filename}")).await {
                    Ok(file) => file,
                    Err(e) => {
                        return Err(io::Error::new(io::ErrorKind::InvalidFilename, e.to_string()));
                    }
                };

                file.write_all(&bytes).await?;

                Ok(())
            }
            Message::Fail { reason } => return Err(io::Error::new(io::ErrorKind::Unsupported, reason)),
            _ => return Err(io::Error::new(io::ErrorKind::Unsupported, "unsupported response to fetch files request"))
        }
    }
}