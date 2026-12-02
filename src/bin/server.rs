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
    let result = read(socket).await?;
    if result.is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "could not parse message"))
    }

    let message = result.unwrap();
    match message {
        Message::FileSend { hash, path, size } => {
            if size >= MAX_FILE_SIZE {
                let answer = Message::Fail {
                    reason: "file too large".to_string()
                };
                send(socket, &answer).await?;
                return Ok(())
            }

            let mut bytes = vec![0u8; size as usize];
            socket.read_exact(&mut bytes).await?;

            let calculated_hash = hex::encode(Sha256::digest(&bytes));
            if hash != calculated_hash {
                let answer = Message::Fail {
                    reason: "hash does not match".to_string(),
                };
                send(socket, &answer).await?;
                return Ok(());
            }

            let filename = path.rsplit('/').next().unwrap();
            let base_path = Server::default().base_path;
            let mut file = match tokio::fs::File::create_new(format!("{base_path}/{filename}")).await {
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
