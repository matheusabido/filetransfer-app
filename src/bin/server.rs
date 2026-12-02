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
                let generic_fail = Message::Fail { reason: "failed to complete operation".to_string() };
                if let Err(e2) = send(&mut socket, &generic_fail).await {
                    eprintln!("Error sending feedback {addr}: {e2}");
                };
                eprintln!("Error handling {addr}: {e}")
            }
        });
    }
}

async fn handle(socket: &mut TcpStream) -> io::Result<()> {
    let message = read(socket).await?;

    match message {
        Message::FileSend { hash, path, server_destination, size } => {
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
            if filename.starts_with(".") {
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

            let intended_path = format!("{base_path}/{server_destination}");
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
