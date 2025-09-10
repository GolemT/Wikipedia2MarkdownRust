use crate::ConversionError;
use percent_encoding::percent_decode_str;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{Semaphore, mpsc};

pub struct ImageHandler {
    client: Arc<reqwest::Client>,
    semaphore: Arc<Semaphore>,
    output_path: PathBuf,
}

impl ImageHandler {
    pub fn new(output_path: PathBuf, max_concurrent: usize) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap();

        Self {
            client: Arc::new(client),
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
            output_path,
        }
    }

    pub async fn get_images(&self, images: Vec<String>) -> Result<(), Vec<ConversionError>> {
        // Remove duplicates
        let unique_images: HashSet<String> = images.into_iter().collect();

        let (tx, mut rx) = mpsc::channel(100);
        for image_url in unique_images {
            // Skip existing files
            let filename = get_image_filename(&image_url);
            if self.output_path.join(&filename).exists() {
                continue;
            }

            let tx = tx.clone();
            let output_path = self.output_path.clone();
            let client = self.client.clone();
            let semaphore = self.semaphore.clone();

            tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap(); // Wait for a free slot

                if let Err(e) = save_image(&image_url, &output_path, &client).await {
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
}

impl Clone for ImageHandler {
    fn clone(&self) -> Self {
        ImageHandler {
            client: self.client.clone(),
            semaphore: self.semaphore.clone(),
            output_path: self.output_path.clone(),
        }
    }
}

async fn save_image(
    url: &str,
    output_path: &Path,
    client: &reqwest::Client,
) -> Result<(), ConversionError> {
    let filename = get_image_filename(url);

    let response = client
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )
        .send()
        .await
        .map_err(|e| ConversionError::ImageError(format!("Unable to download {}: {}", url, e)))?;

    if !response.status().is_success() {
        return Err(ConversionError::ImageError(format!(
            "HTTP {} for {}. Download failed",
            response.status(),
            url
        )));
    }

    let bytes = response.bytes().await.map_err(|e| {
        ConversionError::ImageError(format!(
            "Failed to read bytes from {}: {}. Download failed",
            url, e
        ))
    })?;

    let file_path = output_path.join(filename);
    tokio::fs::write(&file_path, bytes).await.map_err(|e| {
        ConversionError::ImageError(format!(
            "Failed to save {}: {}; Source URL: {}",
            file_path.display(),
            e,
            url
        ))
    })?;

    Ok(())
}

pub fn get_image_filename(url: &str) -> String {
    // Remove Query Parameter
    let url_without_query = url.split('?').next().unwrap_or(url);

    let filename = url_without_query
        .split('/')
        .next_back()
        .unwrap_or("unknown.jpg");
    let decoded = percent_decode_str(filename).decode_utf8_lossy();

    let safe_filename = decoded
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\\' | '/' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .take(200)
        .collect::<String>();

    if safe_filename.trim().is_empty() {
        "unnamed_image.jpg".to_string()
    } else {
        safe_filename
    }
}
