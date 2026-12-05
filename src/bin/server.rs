use std::fs;

use filetransfer_app::{Browseable, protocol::{MAX_FILE_SIZE, Message, read, send}, server::server::Server};
use sha2::{Digest, Sha256};
use tokio::{
    io::{self, AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:7777").await?;
    println!("listening on port 7777");

    Server::default().init();

    loop {
        let (mut socket, addr) = listener.accept().await?;

        tokio::spawn(async move {
            if let Err(e) = handle(&mut socket).await {
                let generic_fail = Message::Fail { reason: format!("failed: {}", e) };
                if let Err(e2) = send(&mut socket, &generic_fail).await {
                    eprintln!("Error sending feedback {addr}: {e2}");
                };
                eprintln!("Error handling {addr}: {e}")
            }
        });
    }
}

async fn handle(mut socket: &mut TcpStream) -> io::Result<()> {
    let message = read(socket).await?;
    let addr = socket.peer_addr().map(|s| s.to_string()).unwrap_or("unknown".to_string());
    println!("{addr} -> {:?}", message);
    match message {
        Message::FileSend { hash, path, destination, size } => {
            if size >= MAX_FILE_SIZE {
                let answer = Message::Fail {
                    reason: "file too large".to_string()
                };
                send(socket, &answer).await?;
                return Ok(())
            }

            let mut bytes = vec![0u8; size as usize];
            socket.read_exact(&mut bytes).await?;
            
            let filename = path.rsplit('/').next().unwrap();
            if filename == ".." {
                let answer = Message::Fail {
                    reason: "invalid filename".to_string(),
                };
                send(socket, &answer).await?;
                return Ok(());
            }

            let calculated_hash = hex::encode(Sha256::digest(&bytes));
            if hash != calculated_hash {
                let answer = Message::Fail {
                    reason: "hash does not match".to_string(),
                };
                send(socket, &answer).await?;
                return Ok(());
            }

            let base_path = Server::default().base_path;

            let actual_destination = destination.map_or("".to_string(), |c| c);
            let intended_path = format!("{base_path}/{actual_destination}");
            let path = match fs::canonicalize(&intended_path) {
                Ok(canon) => canon.to_string_lossy().to_string(),
                Err(e) => {
                    eprintln!("{}", e);
                    let answer = Message::Fail {
                        reason: "invalid destination".to_string(),
                    };
                    send(socket, &answer).await?;
                    return Ok(());
                }
            };

            if !path.starts_with(&base_path) {
                let answer = Message::Fail {
                    reason: "invalid destination".to_string(),
                };
                send(socket, &answer).await?;
                return Ok(());
            }

            let mut file = match tokio::fs::File::create_new(format!("{path}/{filename}")).await {
                Ok(file) => file,
                Err(_) => {
                    let answer: Message = Message::Fail {
                        reason: "could not create file".to_string(),
                    };
                    send(socket, &answer).await?;
                    return Ok(())
                }
            };

            file.write_all(&bytes).await?;
            
            let answer = Message::Ack {};
            send(socket, &answer).await?;
        }
        Message::RequestFile { path } => {
            let base_path = Server::default().base_path;
            let actual_path = format!("{}/{}", base_path, path);
            
            let path = fs::canonicalize(&actual_path)
                .map(|p| p.to_string_lossy().to_string())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidFilename, "file does not exists or has no permission"))?;

            if !path.starts_with(&base_path) {
                return Err(io::Error::new(io::ErrorKind::InvalidFilename, "file does not exists or has no permission"));
            }

            Server::send_file_to_client(&mut socket, &path).await?;
        }
        Message::FileDelete { path } => {
            let base_path = Server::default().base_path;
            let actual_path = format!("{}/{}", base_path, path);
            
            let path = fs::canonicalize(&actual_path)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidFilename, "file does not exists or has no permission"))?;

            if !path.starts_with(&base_path) {
                return Err(io::Error::new(io::ErrorKind::InvalidFilename, "file does not exists or has no permission"));
            }

            if !path.is_dir() {
                tokio::fs::remove_file(path.clone()).await?;
            } else {
                tokio::fs::remove_dir(path.clone()).await?;
            }

            let answer = Message::Ack {};
            send(socket, &answer).await?;
        }
        Message::FolderCreate { path, filename } => {
            let base_path = Server::default().base_path;
            let actual_path = format!("{}/{}", base_path, path);
            
            let path = fs::canonicalize(&actual_path)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidFilename, "file does not exists or has no permission"))?;

            if !path.starts_with(&base_path) {
                return Err(io::Error::new(io::ErrorKind::InvalidFilename, "file does not exists or has no permission"));
            }

            if !path.is_dir() {
                let answer = Message::Fail { reason: "path is not a dir".to_string() };
                send(socket, &answer).await?;
                return Ok(());
            }

            tokio::fs::create_dir(path.join(filename)).await?;
            let answer = Message::Ack {};
            send(socket, &answer).await?;
        }
        Message::ListFiles { path } => {
            let server = Server::default();
            let files = server.get_files_from(&path)?;

            let answer = Message::Files { items: files };
            send(socket, &answer).await?;
        }
        _ => return Ok(())
    }
    Ok(())
}
