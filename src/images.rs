use tokio::sync::mpsc;
use std::path::Path;

#[derive(Debug)]
pub enum ImageError {
    ElementError(String),
    DownloadError(String),
    SaveError(String),
}

pub async fn get_images(images: Vec<String>, output_path: &str) -> Result<(), Vec<ImageError>> {
    let (tx, mut rx) = mpsc::channel(100);
    for image_url in images {
        let tx = tx.clone();
        let output_path = output_path.to_string();

        tokio::spawn(async move {
            if let Err(e) = save_image(&image_url, &output_path).await {
                let _ = tx.send(e).await;
            }
        });
    }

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

async fn save_image(url: &str, output_path: &str) -> Result<(), ImageError> {
    // Dateiname aus URL ableiten
    let filename = get_image_filename(url);

    let client = reqwest::Client::new();
    let response = client.get(url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .send()
        .await
        .map_err(|e| ImageError::DownloadError(e.to_string()))?;

    let bytes = response.bytes().await
        .map_err(|e| ImageError::DownloadError(e.to_string()))?;

    let file_path = Path::new(output_path).join(filename);
    tokio::fs::write(file_path, bytes).await
        .map_err(|e| ImageError::SaveError(e.to_string()))?;

    Ok(())
}

pub fn get_image_filename(url: &str) -> String {
    url.split('/').last()
        .unwrap_or("unknown.jpg")
        .to_string()
}