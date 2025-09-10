use crate::converter::{ConversionContext, ConverterRegistry};
use crate::error::Result;
use scraper::ElementRef;
use std::io::Write;

pub struct ParagraphConverter;

impl ParagraphConverter {
    pub fn new() -> Self {
        Self
    }

    pub fn convert(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        // Check if paragraph has meaningful content
        let has_content = !element.text().collect::<String>().trim().is_empty();

        if has_content {
            writeln!(writer)?; // Empty line before paragraph
            if let Err(e) = registry.convert_children(element, writer, context) {
                eprintln!(
                    "Warning: Failed to convert paragraph children, using fallback: {}",
                    e
                );
                write!(writer, "{}", element.html())?;
            }
            writeln!(writer)?; // Empty line after paragraph
        }
        Ok(())
    }
}
