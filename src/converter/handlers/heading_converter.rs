use std::io::Write;
use scraper::ElementRef;
use crate::error::Result;
use crate::converter::{ConversionContext, ConverterRegistry};

pub struct HeadingConverter;

impl HeadingConverter {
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
        let level = element.value().name().chars().nth(1)
            .and_then(|c| c.to_digit(10))
            .unwrap_or(1) as usize;

        writeln!(writer)?;
        write!(writer, "{} ", "#".repeat(level))?;
        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!("Warning: Failed to convert heading children, using fallback: {}", e);
            write!(writer, "{}", element.html())?;
        }
        writeln!(writer)?;
        Ok(())
    }
}