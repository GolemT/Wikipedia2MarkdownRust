use std::io::Write;
use std::error::Error;
use std::{env, fs};
use std::fs::File;
use std::path::Path;
use scraper::{Html, Selector};

mod images;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let links : Vec<String> = env::args().collect();
    let client = reqwest::Client::new();

    let output_dir = Path::new("output");
    let asset_dir = Path::new("output/assets");
    fs::create_dir_all(output_dir).expect("Failed to create output directory");
    fs::create_dir_all(asset_dir).expect("Failed to create asset directory");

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

                    let html_page = Html::parse_document(&body);
                    let mut images : Vec<String> = vec![];
                    let base_url = get_base_url(link);
                    for element in html_page.select(&Selector::parse("img").unwrap()) {
                        let image_url = element.attr("src").expect("Failed to find img src");
                        let correct_url = make_absolute_url(base_url, image_url); // add domain
                        images.push(correct_url.to_string());
                    }
                    images::get_images(images, output_dir.join("assets")).await.expect("Failed to get images");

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

fn make_absolute_url(base_url: &str, image_url: &str) -> String {
    if image_url.starts_with("//") {
        format!("https:{}", image_url)
    } else if image_url.starts_with("/") {
        format!("https://{}{}", base_url, image_url)
    } else {
        image_url.to_string()
    }
}

fn get_base_url(full_url: &str) -> &str {
    full_url.split("/wiki/").next().unwrap_or(full_url)
}