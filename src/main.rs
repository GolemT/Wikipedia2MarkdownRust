use std::env;
use wikipediaConverter::{Config, WikiConverter};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Sammle URLs aus Kommandozeilenargumenten (wie im Original)
    let links: Vec<String> = env::args().skip(1).collect();

    if links.is_empty() {
        eprintln!("Usage: {} <wikipedia_url> [more_urls...]", env::args().next().unwrap());
        std::process::exit(1);
    }

    // Konfiguration
    let config = Config {
        output_dir: "output".into(),
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string(),
        save_html: true,  // Wie im Original - HTML speichern!
    };

    // Converter erstellen
    let converter = WikiConverter::new(config)?;

    // Alle Links konvertieren
    for link in links {
        println!("Processing: {}", link);
        match converter.process(&link).await {
            Ok(filename) => println!("✓ Saved: {}", filename),
            Err(e) => eprintln!("✗ Error processing {}: {}", link, e),
        }
    }

    Ok(())
}