use filetransfer_app::{Browseable, server::browser::ServerBrowser};
use tokio::{
    fs::File,
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:7878").await?;
    println!("listening on port 7878");

    let server = ServerBrowser::default();
    server.init();

    server
        .get_files_from("/")?
        .iter()
        .for_each(|f| println!("{:?}", f));

    Ok(())

    // loop {
    //     let (socket, addr) = listener.accept().await?;

    //     tokio::spawn(async move {
    //         if let Err(e) = handle(socket).await {
    //             eprintln!("Error handling {addr}: {e}")
    //         }
    //     });
    // }
}

async fn handle(mut socket: TcpStream) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create("received.txt").await?;
    let bytes = tokio::io::copy(&mut socket, &mut file).await?;
    println!("Received {bytes} bytes");
    Ok(())
}
