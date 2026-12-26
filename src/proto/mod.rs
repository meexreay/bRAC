use std::{error::Error, sync::Arc, time::Duration};

use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::TcpStream,
};

use arti_client::{DataStream, TorClient};
use tokio_io_timeout::TimeoutStream;
use tor_rtcompat::PreferredRuntime;

use std::pin::Pin;

use url::parse_rac_url;

use crate::BoxedError;

mod url;

/// Create RAC connection
///
/// host - host string, example: "example.com:12345", "example.com" (see RAC URL)
pub async fn connect(
    host: &str,
    tor_client: Arc<TorClient<PreferredRuntime>>,
) -> Result<Pin<Box<TimeoutStream<DataStream>>>, BoxedError> {
    let (host, ssl, wrac) = parse_rac_url(host).ok_or::<BoxedError>("url parse error".into())?;

    if wrac || ssl {
        return Err("no protocol support yet".into());
    }

    let mut stream = TimeoutStream::new(tor_client.connect(&host).await?);

    stream.set_read_timeout(Some(Duration::from_secs(30)));
    stream.set_write_timeout(Some(Duration::from_secs(30)));

    Ok(Box::pin(stream))
}

pub async fn test_connection(
    tor_client: Arc<TorClient<PreferredRuntime>>,
) -> Result<String, BoxedError> {
    let mut stream = tor_client.connect(("ident.me", 80)).await?;

    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: ident.me\r\nConnection: close\r\n\r\n")
        .await?;
    stream.flush().await?;

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await?;

    let buf = String::from_utf8(buf)?;
    let buf = buf.replace("\r", "");
    let (_, addr) = buf.split_once("\n\n").ok_or::<&str>("h".into())?;

    Ok(addr.trim().to_string())
}

/// Send message
///
/// stream - any stream that can be written to
/// message - message text
pub async fn send_message(
    stream: &mut (impl AsyncWrite + Unpin),
    message: &str,
) -> Result<(), BoxedError> {
    stream
        .write_all(format!("\x01{message}").as_bytes())
        .await?;
    stream.flush().await?;
    Ok(())
}

/// Register user
///
/// stream - any stream that can be written to
/// name - user name
/// password - user password
/// remove_null - remove null bytes on reading
///
/// returns whether the user was registered
pub async fn register_user(
    stream: &mut (impl AsyncWrite + AsyncRead + Unpin),
    name: &str,
    password: &str,
) -> Result<bool, BoxedError> {
    stream
        .write_all(format!("\x03{name}\n{password}").as_bytes())
        .await?;
    stream.flush().await?;
    if let Ok(out) = skip_null(stream).await {
        Ok(out[0] == 0)
    } else {
        Ok(true)
    }
}

/// Send message with auth
///
/// stream - any stream that can be written to
/// message - message text
/// name - user name
/// password - user password
/// remove_null - remove null bytes on reading
///
/// returns 0 if the message was sent successfully
/// returns 1 if the user does not exist
/// returns 2 if the password is incorrect
pub async fn send_message_auth(
    stream: &mut (impl AsyncWrite + AsyncRead + Unpin),
    name: &str,
    password: &str,
    message: &str,
) -> Result<u8, BoxedError> {
    stream
        .write_all(format!("\x02{name}\n{password}\n{message}").as_bytes())
        .await?;
    stream.flush().await?;
    if let Ok(out) = skip_null(stream).await {
        Ok(out[0])
    } else {
        Ok(0)
    }
}

/// Skip null bytes and return first non-null byte
pub async fn skip_null(stream: &mut (impl AsyncRead + Unpin)) -> Result<Vec<u8>, BoxedError> {
    loop {
        let mut buf = vec![0; 1];
        stream.read_exact(&mut buf).await?;
        if buf[0] != 0 {
            break Ok(buf);
        }
    }
}

/// remove trailing null bytes in vector
pub fn remove_trailing_null(vec: &mut Vec<u8>) -> Result<(), BoxedError> {
    while vec.ends_with(&[0]) {
        vec.remove(vec.len() - 1);
    }
    Ok(())
}

/// Read messages
///
/// max_messages - max messages in list
/// last_size - last returned packet size
/// remove_null - start with skipping null bytes
/// chunked - is chunked reading enabled
///
/// returns (messages, packet size)
pub async fn read_messages(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    max_messages: usize,
    last_size: usize,
    chunked: bool,
) -> Result<Option<(Vec<String>, usize)>, BoxedError> {
    stream.write_all(&[0x00]).await?;
    stream.flush().await?;

    let packet_size = {
        let mut data = skip_null(stream).await?;
        let mut buf = vec![0; 10];
        let len = stream.read(&mut buf).await?;
        buf.truncate(len);
        data.append(&mut buf);
        remove_trailing_null(&mut data)?;

        String::from_utf8(data)?
            .trim_matches(char::from(0))
            .parse()?
    };

    if last_size == packet_size {
        return Ok(None);
    }

    let to_read = if !chunked || last_size == 0 {
        stream.write_all(&[0x01]).await?;
        packet_size
    } else {
        stream
            .write_all(format!("\x02{}", last_size).as_bytes())
            .await?;
        packet_size - last_size
    };
    stream.flush().await?;

    let mut packet_data = skip_null(stream).await?;
    let mut buf = vec![0; to_read - 1];
    stream.read_exact(&mut buf).await?;
    packet_data.append(&mut buf);

    let packet_data = String::from_utf8_lossy(&packet_data).to_string();

    let lines: Vec<&str> = packet_data.split("\n").collect();
    let lines: Vec<String> = lines
        .clone()
        .into_iter()
        .skip(if lines.len() >= max_messages {
            lines.len() - max_messages
        } else {
            0
        })
        .map(|o| o.to_string())
        .collect();

    Ok(Some((lines, packet_size)))
}
