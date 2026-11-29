use tokio::{
    fs::File,
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:7878").await?;
    println!("listening on port 7878");

    loop {
        let (socket, addr) = listener.accept().await?;

        tokio::spawn(async move {
            if let Err(e) = handle(socket).await {
                eprintln!("Error handling {addr}: {e}")
            }
        });
    }
}

async fn handle(mut socket: TcpStream) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create("received.txt").await?;
    let bytes = tokio::io::copy(&mut socket, &mut file).await?;
    println!("Received {bytes} bytes");
    Ok(())
}
