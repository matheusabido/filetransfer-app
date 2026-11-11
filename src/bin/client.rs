use filetransfer_app::Result;
use tokio::{fs::File, io::AsyncWriteExt, net::TcpStream};

#[tokio::main]
async fn main() -> Result<()> {
    let mut file = File::open("test.txt").await?;
    let mut socket = TcpStream::connect("127.0.0.1:7878").await?;

    let bytes = tokio::io::copy(&mut file, &mut socket).await?;

    socket.shutdown().await?;

    println!("Sent {bytes} bytes!");
    Ok(())
}
