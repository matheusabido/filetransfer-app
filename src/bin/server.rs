use filetransfer_app::{protocol::{Message, read}, server::browser::ServerBrowser};
use tokio::{
    io::{self}, net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:7777").await?;
    println!("listening on port 7777");

    let server = ServerBrowser::default();
    server.init();

    loop {
        let (socket, addr) = listener.accept().await?;

        tokio::spawn(async move {
            if let Err(e) = handle(socket).await {
                eprintln!("Error handling {addr}: {e}")
            }
        });
    }
}

async fn handle(mut socket: TcpStream) -> io::Result<Option<Message>> {
    let result = read(&mut socket).await?;
    if result.is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "could not parse message"))
    }

    let message = result.unwrap();
    println!("{:?}", message);
    Ok(None)
}
