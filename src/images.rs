use tokio::sync::mpsc;
use std::path::{Path, PathBuf};
use percent_encoding::percent_decode_str;

#[derive(Debug)]
#[allow(dead_code)]
pub enum ImageError {
    DownloadError(String),
    SaveError(String),
}

pub async fn get_images(images: Vec<String>, output_path: PathBuf) -> Result<(), Vec<ImageError>> {
    let (tx, mut rx) = mpsc::channel(100);
    for image_url in images {
        let tx = tx.clone();
        let output_path = output_path.clone();

        tokio::spawn(async move {
            if let Err(e) = save_image(&image_url, &output_path).await {
                let _ = tx.send(e).await;
            }
        });
    }

    drop(tx);

    let mut errors = Vec::new();
    while let Some(error) = rx.recv().await {
        errors.push(error);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

async fn save_image(url: &str, output_path: &Path) -> Result<(), ImageError> {
    let filename = get_image_filename(url);

    let client = reqwest::Client::new();
    let response = client.get(url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .send()
        .await
        .map_err(|e| ImageError::DownloadError(format!("Failed to request {}: {}", url, e)))?;

    if !response.status().is_success() {
        return Err(ImageError::DownloadError(format!("HTTP {} for {}", response.status(), url)));
    }

    let bytes = response.bytes().await
        .map_err(|e| ImageError::DownloadError(format!("Failed to read bytes from {}: {}", url, e)))?;

    let file_path = output_path.join(filename);
    tokio::fs::write(&file_path, bytes).await
        .map_err(|e| ImageError::SaveError(format!("Failed to save {}: {}; Source URL: {}", file_path.display(), e, url)))?;

    Ok(())
}

pub fn get_image_filename(url: &str) -> String {
    let filename = url.split('/').last().unwrap_or("unknown.jpg");
    let decoded = percent_decode_str(filename).decode_utf8_lossy();

    // Replace invalid Signs
    let safe_filename = decoded
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\\' | '/' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect::<String>();

    // Fallback if empty
    if safe_filename.trim().is_empty() {
        "unnamed_image.jpg".to_string()
    } else {
        safe_filename
    }
}