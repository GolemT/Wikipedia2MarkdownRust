mod converter;
mod error;
mod image_handler;
mod utils;
mod writer;

pub use error::{ConversionError, Result};

use crate::writer::MarkdownFormatter;
use scraper::{ElementRef, Html, Selector};
use std::fs;
use std::path::PathBuf;

// Constants for selectors - main content detection
const MAIN_CONTENT_SELECTORS: &[&str] = &[
    ".mw-parser-output", // Modern Wikipedia main content wrapper
    "#mw-content-text",  // Wikipedia content text container
    ".mw-body-content",  // Wikipedia body content
    "#bodyContent",      // Wikipedia main content (older)
    "#content",          // Wikipedia content wrapper
    "main",              // Semantic HTML5 main element
    "article",           // Article content
    "[role='main']",     // ARIA main role
    "#main",             // Common ID
    ".main",             // Common class
    ".content",          // Common class
    ".post-content",     // Blog posts
    ".entry-content",    // WordPress posts
    ".article-body",     // News articles
    ".story-body",       // News stories
];

// Elements to exclude during preprocessing (currently unused - kept for future enhancement)
#[allow(dead_code)]
const EXCLUDE_SELECTORS: &[&str] = &[
    // Basic structural elements
    "head",
    "script",
    "style",
    "noscript",
    // Navigation and UI elements
    "nav",
    "header",
    "footer",
    "aside",
    ".vector-header",
    ".vector-main-menu",
    ".vector-sidebar",
    "#siteNotice",
    "#localNotice",
    "#firstHeading",
    // Wikipedia specific (keep infobox for conversion)
    ".navbox",
    ".mbox",
    ".ambox",
    ".tmbox",
    "#toc",
    ".toc",
    "#catlinks",
    ".printfooter",
    ".vector-menu",
    ".vector-dropdown",
    ".vector-search-box",
    // Generic exclusions
    ".nav",
    ".navigation",
    ".header",
    ".footer",
    ".sidebar",
    ".menu",
    ".ad",
    ".advertisement",
    ".social",
    ".share",
    "#nav",
    "#navigation",
    "#header",
    "#footer",
    "#sidebar",
    "[role='navigation']",
    "[role='banner']",
    "[role='contentinfo']",
    ".comments",
    "#comments",
    ".related",
    ".recommended",
];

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
        // Create directories
        fs::create_dir_all(&config.output_dir)?;

        // HTTP Client with User-Agent
        let client = reqwest::Client::builder()
            .user_agent(&config.user_agent)
            .build()?;

        // Image Handler
        let image_handler = image_handler::ImageHandler::new(
            config.output_dir.join("assets"),
            20, // max concurrent downloads
        );

        Ok(Self {
            config,
            client,
            image_handler,
        })
    }

    pub async fn process(&self, url: &str) -> Result<String> {
        // 1. Fetch HTML
        let response = self.client.get(url).send().await?;
        if !response.status().is_success() {
            return Err(ConversionError::HttpError(response.status()));
        }
        let body = response.text().await?;

        // 2. Parse HTML
        let html_page = Html::parse_document(&body);

        // 3. Create folder structure
        let folder_name = self.create_folder_name(url);
        let article_dir = self.config.output_dir.join(&folder_name);
        let assets_dir = article_dir.join("assets");

        // Create directories
        fs::create_dir_all(&article_dir)?;
        fs::create_dir_all(&assets_dir)?;

        // 4. Extract and download images with error handling
        let images = self.extract_images(&html_page, url);

        if !images.is_empty() {
            println!(
                "  Downloading {} images to {}/assets/",
                images.len(),
                folder_name
            );

            // Create new ImageHandler for this specific article
            let image_handler = image_handler::ImageHandler::new(assets_dir, 20);
            if let Err(errors) = image_handler.get_images(images).await {
                eprintln!(
                    "Warning: Failed to download some images ({} errors)",
                    errors.len()
                );
                for error in &errors {
                    eprintln!("  - {}", error);
                }
                // Continue processing even if image download fails
            }
        }

        // 5. Convert HTML to Markdown and save
        let filename = format!("{}.md", folder_name);
        let filepath = article_dir.join(&filename);
        let mut output = fs::File::create(&filepath)?;
        let mut formatter = MarkdownFormatter::new(&mut output);
        self.convert_to_markdown(&html_page, &mut formatter, url)?;

        Ok(format!("{}/{}", folder_name, filename))
    }

    fn convert_to_markdown(
        &self,
        html: &Html,
        formatter: &mut MarkdownFormatter,
        url: &str,
    ) -> Result<()> {
        // Initialize the dispatcher with comprehensive error handling
        let registry = converter::ConverterRegistry::new();
        let mut context = converter::ConversionContext::new(url);

        // Find main content using improved selector strategy
        let mut content_found = false;

        for selector_str in MAIN_CONTENT_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str)
                && let Some(content) = html.select(&selector).next()
            {
                // Check if content has sufficient text before using it
                let content_text = content.text().collect::<String>();
                if content_text.trim().len() < 50 {
                    continue; // Skip empty or too-short content, try next selector
                }

                content_found = true;
                match registry.convert(&content, formatter.writer, &mut context) {
                    Ok(()) => break, // Success, stop trying other selectors
                    Err(e) => {
                        eprintln!(
                            "Warning: Conversion failed for selector '{}', trying next fallback: {}",
                            selector_str, e
                        );
                        // Continue to next selector
                    }
                }
            }
        }

        // Ultimate fallback: process the entire document body
        if !content_found {
            eprintln!(
                "Warning: Could not find main content with any selector, processing entire document"
            );
            if let Ok(body_selector) = Selector::parse("body") {
                if let Some(body) = html.select(&body_selector).next() {
                    if let Err(e) = registry.convert(&body, formatter.writer, &mut context) {
                        eprintln!(
                            "Warning: Full document conversion failed, using raw HTML fallback: {}",
                            e
                        );
                        write!(formatter.writer, "{}", body.html())?;
                    }
                } else {
                    // Absolute fallback: write entire HTML document
                    eprintln!("Warning: No body found, using entire HTML document");
                    write!(formatter.writer, "{}", html.html())?;
                }
            }
        }

        // Log any warnings collected during conversion
        if !context.warnings.is_empty() {
            eprintln!(
                "Conversion completed with {} warnings:",
                context.warnings.len()
            );
            for warning in &context.warnings {
                eprintln!("  - {}", warning);
            }
        }

        Ok(())
    }

    /// Clean content by filtering out excluded elements during conversion
    #[allow(dead_code)]
    fn clean_content<'a>(&self, element: &ElementRef<'a>) -> ElementRef<'a> {
        // For now, return the element as-is and let the converter handle exclusions
        // We'll implement exclusion logic in the converter itself
        *element
    }

    /// Check if an element should be excluded based on exclude selectors
    #[allow(dead_code)]
    fn should_exclude_element(&self, element: &ElementRef) -> bool {
        let tag_name = element.value().name();
        let class = element.value().attr("class").unwrap_or("");
        let id = element.value().attr("id").unwrap_or("");
        let role = element.value().attr("role").unwrap_or("");

        for exclude_pattern in EXCLUDE_SELECTORS {
            // Handle different selector types
            if let Some(class_name) = exclude_pattern.strip_prefix('.') {
                // Class selector
                if class.contains(class_name) {
                    return true;
                }
            } else if let Some(id_name) = exclude_pattern.strip_prefix('#') {
                // ID selector
                if id == id_name {
                    return true;
                }
            } else if exclude_pattern.starts_with('[') && exclude_pattern.ends_with(']') {
                // Attribute selector like [role='navigation']
                if exclude_pattern.contains("role='navigation'") && role == "navigation" {
                    return true;
                }
                if exclude_pattern.contains("role='banner'") && role == "banner" {
                    return true;
                }
                if exclude_pattern.contains("role='contentinfo'") && role == "contentinfo" {
                    return true;
                }
            } else {
                // Tag selector
                if tag_name == *exclude_pattern {
                    return true;
                }
            }
        }

        false
    }

    fn create_folder_name(&self, url: &str) -> String {
        // Create clean folder name from URL
        let mut folder_name = url
            .replace("https://", "")
            .replace("http://", "")
            .replace(&['/', '?', '#', ':', '*', '<', '>', '|', '"'][..], "_");

        // Remove .html if present
        if folder_name.ends_with(".html") {
            folder_name.truncate(folder_name.len() - 5);
        }

        // Limit length (Windows path limit)
        if folder_name.len() > 100 {
            folder_name.truncate(100);
        }

        folder_name
    }

    fn extract_images(&self, html: &Html, page_url: &str) -> Vec<String> {
        let mut images = Vec::new();
        let base_url = utils::get_base_url(page_url);

        // Extract all image URLs from the document
        for element in html.select(&Selector::parse("img").unwrap()) {
            if let Some(image_url) = element.attr("src") {
                let absolute_url = utils::make_absolute_url(base_url, image_url);
                images.push(absolute_url);
            }
        }

        images
    }

    #[allow(dead_code)]
    fn create_filename(&self, url: &str) -> String {
        // Create filename from URL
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
