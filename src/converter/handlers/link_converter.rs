use std::io::Write;
use scraper::ElementRef;
use crate::error::Result;
use crate::converter::{ConversionContext, ConverterRegistry};

pub struct LinkConverter;

impl LinkConverter {
    pub fn new() -> Self {
        Self
    }

    pub fn convert(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        _registry: &ConverterRegistry
    ) -> Result<()> {
        let href = element.value().attr("href").unwrap_or("#");
        let text = element.text().collect::<String>().trim().to_string();
        
        // Skip links with no meaningful text or href
        if text.is_empty() || href == "#" || href.is_empty() {
            return Ok(());
        }

        // Adjust Wikipedia-internal links using the page's base URL
        let full_url = if href.starts_with("/") {
            format!("{}{}", context.base_url, href)
        } else {
            href.to_string()
        };

        if context.in_table {
            // In tables only text (links can break tables)
            write!(writer, "{}", text)?;
        } else {
            write!(writer, "[{}]({})", text, full_url)?;
        }

        Ok(())
    }
}