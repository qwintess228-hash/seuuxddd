use std::path::Path;
use futures_util::StreamExt;
use sha1::{Digest, Sha1};
use tokio::io::AsyncWriteExt;
use crate::error::{AppError, AppResult};

pub async fn download(client: &reqwest::Client, url: &str, dest: &Path, expected_sha1: Option<&str>) -> AppResult<()> {
    if dest.exists() {
        if let Some(expected) = expected_sha1 {
            if file_sha1(dest).map(|h| h.eq_ignore_ascii_case(expected)).unwrap_or(false) { return Ok(()); }
        } else { return Ok(()); }
    }
    if let Some(parent) = dest.parent() { tokio::fs::create_dir_all(parent).await?; }
    let tmp = dest.with_extension("part");
    let res = client.get(url).send().await?.error_for_status()?;
    let mut stream = res.bytes_stream();
    let mut file = tokio::fs::File::create(&tmp).await?;
    let mut hasher = Sha1::new();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        hasher.update(&bytes);
        file.write_all(&bytes).await?;
    }
    file.flush().await?;
    let actual = format!("{:x}", hasher.finalize());
    if let Some(expected) = expected_sha1 {
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(AppError::Msg(format!("SHA-1 mismatch for {}: expected {}, got {}", url, expected, actual)));
        }
    }
    tokio::fs::rename(&tmp, dest).await?;
    Ok(())
}

pub fn file_sha1(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}