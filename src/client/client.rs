use std::{fs, path::Path};

use sha2::{Digest, Sha256};
use tokio::{io::{self, AsyncWriteExt}, net::TcpStream};

use crate::{Browseable, File, protocol::{Message, read, send}, sort_files_by_name};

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
                    is_client: true,
                },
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
            server_destination: destination.unwrap_or_default(),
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
}