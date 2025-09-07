mod images;

use std::env;
use reqwest;
//use scraper::{Html, Selector};
use std::error::Error;
use std::fs::{self, File};
use std::io::{Write};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let links: Vec<String> = env::args().collect();
    // Define the output directory path
    let output_dir = Path::new("output");
    fs::create_dir_all(&output_dir).expect("Failed to creat Dir");
    
    for link in links.iter().skip(1){
        
        match reqwest::get(link).await {
            Ok(response) => {
                if response.status().is_success(){
                    let body = response.text().await.expect("Explodiert bei der response");

                    let mut filename = link.clone();
                    filename = filename.replace("https://", "");
                    filename = filename.replace(&['/', '?', '#', ':', '*'][..], "_");
                    filename = format!("{}.txt", filename);
                    
                    let filepath = output_dir.join(&filename);
                    let mut output = File::create(&filepath).expect("Explodiert beim erstellen der Datei");
                    
                    //let html_page = Html::parse_document(&body);
                    write!(output, "{}", body).expect("Explodiert beim erstellen des Files");
                    println!("Successfully saved to {:?}", &filepath);

                } else{
                    eprintln!("Error: Status code {} for URL {}", response.status(), link);
                }
            }
            Err(e) => {
                eprintln!("Failed to fetch {}: {}", link, e)
            }
        }
    }

    Ok(())

}
