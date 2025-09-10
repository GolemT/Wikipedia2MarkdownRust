use crate::converter::ConversionContext;
use crate::error::Result;
use scraper::ElementRef;
use std::io::Write;

pub struct ImageConverter;

impl ImageConverter {
    pub fn new() -> Self {
        Self
    }

    pub fn convert(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
    ) -> Result<()> {
        let src = element.value().attr("src").unwrap_or("");
        let alt = element.value().attr("alt").unwrap_or("");

        // Bild-URL für Download sammeln
        if !src.is_empty() {
            let absolute_url = crate::utils::make_absolute_url(&context.base_url, src);
            context.images.push(absolute_url);
        }

        // Markdown-Bild schreiben
        let filename = crate::image_handler::get_image_filename(src);
        writeln!(writer, "![{}](./assets/{})", alt, filename)?;
        Ok(())
    }
}
