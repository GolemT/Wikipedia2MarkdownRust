mod error;
mod image_handler;
mod utils;
mod writer;
mod converter;

pub use error::{ConversionError, Result};

use std::path::PathBuf;
use std::fs;
use std::io::Write;
use scraper::{Html, Selector};
use crate::writer::MarkdownFormatter;

pub struct Config {
    pub output_dir: PathBuf,
    pub user_agent: String,
}

impl Clone for Config {
    fn clone(&self) -> Config {
        Config {
            output_dir: self.output_dir.clone(),
            user_agent: self.user_agent.clone(),
        }
    }
}

pub struct WikiConverter {
    config: Config,
    client: reqwest::Client,
    image_handler: image_handler::ImageHandler,
}

impl WikiConverter {
    pub fn new(config: Config) -> Result<Self> {
        // Verzeichnisse erstellen (wie im Original)
        fs::create_dir_all(&config.output_dir)?;

        // HTTP Client mit User-Agent
        let client = reqwest::Client::builder()
            .user_agent(&config.user_agent)
            .build()?;

        // Image Handler
        let image_handler = image_handler::ImageHandler::new(
            config.output_dir.join("assets"),
            20,  // max concurrent downloads
        );

        Ok(Self {
            config,
            client,
            image_handler,
        })
    }

    pub async fn process(&self, url: &str) -> Result<String> {
        // 1. HTML abrufen (wie im Original)
        let response = self.client.get(url).send().await?;
        if !response.status().is_success() {
            return Err(ConversionError::HttpError(response.status()));
        }
        let body = response.text().await?;

        // 2. HTML parsen
        let html_page = Html::parse_document(&body);

        // 3. Ordnerstruktur erstellen
        let folder_name = self.create_folder_name(url);
        let article_dir = self.config.output_dir.join(&folder_name);
        let assets_dir = article_dir.join("assets");

        // Erstelle Verzeichnisse
        fs::create_dir_all(&article_dir)?;
        fs::create_dir_all(&assets_dir)?;

        // 4. Bilder extrahieren und downloaden
        let images = self.extract_images(&html_page, url);

        if !images.is_empty() {
            println!("  Downloading {} images to {}/assets/", images.len(), folder_name);

            // Erstelle neuen ImageHandler für diesen spezifischen Artikel
            let image_handler = image_handler::ImageHandler::new(assets_dir, 20);
            image_handler.get_images(images).await
                .map_err(|e| ConversionError::ImageError(format!("{:?}", e)))?;
        }

        // 5. HTML/Markdown speichern
        let filename = format!("{}.md", folder_name);
        let filepath = article_dir.join(&filename);
        let mut output = fs::File::create(&filepath)?;
        write!(output, "{}", body)?;

        Ok(format!("{}/{}", folder_name, filename))
    }

    fn convert_to_markdown(&self, html: &Html, formatter: &mut MarkdownFormatter) -> Result<()> {
        // Hier würde die Dispatcher-Logik kommen
        let registry = converter::ConverterRegistry::new();
        let mut context = converter::ConversionContext::default();

        // Finde Content
        let selector = Selector::parse("#bodyContent").unwrap();
        if let Some(content) = html.select(&selector).next() {
            registry.convert(&content, formatter.writer, &mut context)?;
        }

        Ok(())
    }

    fn create_folder_name(&self, url: &str) -> String {
        // Erstelle sauberen Ordnernamen aus URL
        let mut folder_name = url
            .replace("https://", "")
            .replace("http://", "")
            .replace(&['/', '?', '#', ':', '*', '<', '>', '|', '"'][..], "_");

        // Entferne .html falls vorhanden
        if folder_name.ends_with(".html") {
            folder_name.truncate(folder_name.len() - 5);
        }

        // Begrenze Länge (Windows Pfadlimit)
        if folder_name.len() > 100 {
            folder_name.truncate(100);
        }

        folder_name
    }

    fn extract_images(&self, html: &Html, page_url: &str) -> Vec<String> {
        let mut images = Vec::new();
        let base_url = utils::get_base_url(page_url);

        // Genau wie im Original
        for element in html.select(&Selector::parse("img").unwrap()) {
            if let Some(image_url) = element.attr("src") {
                let absolute_url = utils::make_absolute_url(base_url, image_url);
                images.push(absolute_url);
            }
        }

        images
    }

    fn create_filename(&self, url: &str) -> String {
        // Genau wie im Original
        let mut filename = url.replace("https://", "");
        filename = filename.replace(&['/', '?', '#', ':', '*'][..], "_");
        format!("{}.md", filename)
    }
}

impl Clone for WikiConverter {
    fn clone(&self) -> Self {
        WikiConverter {
            config: self.config.clone(),
            client: self.client.clone(),
            image_handler: self.image_handler.clone(),
        }
    }
}