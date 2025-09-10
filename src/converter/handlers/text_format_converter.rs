use crate::converter::{ConversionContext, ConverterRegistry};
use crate::error::Result;
use scraper::ElementRef;
use std::io::Write;

pub struct TextFormatConverter;

impl TextFormatConverter {
    pub fn new() -> Self {
        Self
    }

    pub fn convert_bold(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        write!(writer, "**")?;
        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!(
                "Warning: Failed to convert bold children, using fallback: {}",
                e
            );
            write!(writer, "{}", element.html())?;
        } else {
            write!(writer, "**")?;
        }
        Ok(())
    }

    pub fn convert_italic(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        write!(writer, "*")?;
        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!(
                "Warning: Failed to convert italic children, using fallback: {}",
                e
            );
            write!(writer, "{}", element.html())?;
        } else {
            write!(writer, "*")?;
        }
        Ok(())
    }

    pub fn convert_code(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        write!(writer, "`")?;
        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!(
                "Warning: Failed to convert code children, using fallback: {}",
                e
            );
            write!(writer, "{}", element.html())?;
        } else {
            write!(writer, "`")?;
        }
        Ok(())
    }

    pub fn convert_code_block(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        context.in_code_block = true;
        writeln!(writer, "```")?;
        registry.convert_children(element, writer, context)?;
        writeln!(writer, "```")?;
        context.in_code_block = false;
        Ok(())
    }

    pub fn convert_blockquote(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        _context: &mut ConversionContext,
        _registry: &ConverterRegistry,
    ) -> Result<()> {
        writeln!(writer)?;
        for line in element.text().collect::<String>().lines() {
            writeln!(writer, "> {}", line)?;
        }
        writeln!(writer)?;
        Ok(())
    }

    pub fn convert_superscript(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        write!(writer, "^")?;
        registry.convert_children(element, writer, context)?;
        Ok(())
    }

    pub fn convert_subscript(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        write!(writer, "~")?;
        registry.convert_children(element, writer, context)?;
        Ok(())
    }
}
