use serde::{Deserialize, Serialize};
use tokio::io::{self, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::File;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    ListFiles {
        path: String,
    },
    Files {
        items: Vec<File>,
    },
    RequestFile {
        path: String,
    },
    FileSend {
        path: String,
        hash: String,
        destination: Option<String>,
        size: u64,
    },
    FileDelete {
        path: String,
    },
    FolderCreate {
        path: String,
        filename: String,
    },
    Ack {},
    Fail {
        reason: String,
    },
}

pub const MAX_MESSAGE_SIZE: u32 = 1024 * 1024;
pub const MAX_FILE_SIZE: u64 = 256 * 1024 * 1024;

pub async fn send<W>(writer: &mut W, message: &Message) -> io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    let bytes = serde_json::to_vec(message)?;
    let len = u32::try_from(bytes.len())
        .ok()
        .filter(|&l| l <= MAX_MESSAGE_SIZE)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "message too long"))?;

    writer.write_u32(len).await?;
    writer.write_all(&bytes).await?;
    writer.flush().await
}

pub async fn read<R>(reader: &mut R) -> io::Result<Message>
where
    R: AsyncRead + Unpin,
{
    let len = match reader.read_u32().await {
        Ok(len) => len,
        Err(e) => return Err(e),
    };

    if len > MAX_MESSAGE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message too long",
        ));
    }

    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf).await?;

    let result = serde_json::from_slice(&buf)?;
    Ok(result)
}
