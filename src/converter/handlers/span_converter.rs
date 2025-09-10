use std::io::Write;
use scraper::ElementRef;
use crate::error::Result;
use crate::converter::{ConversionContext, ConverterRegistry};

pub struct SpanConverter;

impl SpanConverter {
    pub fn new() -> Self {
        Self
    }

    pub fn convert(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry
    ) -> Result<()> {
        // Wikipedia uses many spans for styling - mostly ignore
        if let Some(class) = element.value().attr("class")
            && class.contains("mw-editsection") {
                // Ignore edit links
                return Ok(());
            }
        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!("Warning: Failed to convert span children, using fallback: {}", e);
            write!(writer, "{}", element.html())?;
        }
        Ok(())
    }
}