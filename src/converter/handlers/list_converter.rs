use crate::converter::{ConversionContext, ConverterRegistry};
use crate::error::Result;
use scraper::ElementRef;
use std::io::Write;

pub struct ListConverter;

impl ListConverter {
    pub fn new() -> Self {
        Self
    }

    pub fn convert_list(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
        ordered: bool,
    ) -> Result<()> {
        context.list_depth += 1;
        context.list_ordered.push(ordered);

        if ordered {
            context.list_counter.push(1);
        }

        writeln!(writer)?;
        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!(
                "Warning: Failed to convert list children, using fallback: {}",
                e
            );
            write!(writer, "{}", element.html())?;
        }

        context.list_depth -= 1;
        context.list_ordered.pop();
        if ordered {
            context.list_counter.pop();
        }

        Ok(())
    }

    pub fn convert_list_item(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        let indent = "  ".repeat(context.list_depth.saturating_sub(1));

        if context.list_ordered.last() == Some(&true) {
            let counter = context.list_counter.last_mut().unwrap();
            write!(writer, "{}{}. ", indent, counter)?;
            *counter += 1;
        } else {
            write!(writer, "{}* ", indent)?;
        }

        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!(
                "Warning: Failed to convert list item children, using fallback: {}",
                e
            );
            write!(writer, "{}", element.html())?;
        }
        writeln!(writer)?;
        Ok(())
    }
}
