use std::io::Write;
use std::error::Error;
use std::{env, fs};
use std::fs::File;
use std::path::Path;
use scraper::{Html};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let links : Vec<String> = env::args().collect();
    let client = reqwest::Client::new();

    let output_dir = Path::new("output");
    fs::create_dir_all(output_dir).expect("Failed to create output directory");

    for link in links.iter().skip(1) {
        let response = client.get(link)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await;
        match response {
            Ok(response) => {
                if response.status().is_success() {
                    let body = response.text().await.expect("Failed to read response body");

                    let mut filename = link.clone();
                    filename = filename.replace("https://", "");
                    filename = filename.replace(&['/', '?', '#', ':', '*'][..], "_");
                    filename = format!("{}.html", filename);

                    let filepath = output_dir.join(&filename);
                    let mut output = File::create(&filepath).expect("Failed to create file");

                    // let html_parse = Html::parse_document(&body);
                    write!(output, "{}", body).expect("Failed to write to file");
                } else {
                    eprintln!("{}", response.status());
                }
            }
            Err(e) => {
                eprintln!("Error before getting response: {}", e);
            }
        }
    }

    Ok(())
}
