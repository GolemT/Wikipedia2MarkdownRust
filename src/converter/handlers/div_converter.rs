use crate::converter::{ConversionContext, ConverterRegistry};
use crate::error::Result;
use scraper::ElementRef;
use std::io::Write;

pub struct DivConverter;

impl DivConverter {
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
        // Check if this div should be treated as a block-level element
        let should_add_spacing = self.should_add_spacing(element);

        if should_add_spacing {
            writeln!(writer)?; // Add spacing before div content
        }

        if let Err(e) = registry.convert_children(element, writer, context) {
            eprintln!(
                "Warning: Failed to convert div children, using fallback: {}",
                e
            );
            write!(writer, "{}", element.html())?;
        }

        if should_add_spacing {
            writeln!(writer)?; // Add spacing after div content
        }

        Ok(())
    }

    fn should_add_spacing(&self, element: &ElementRef) -> bool {
        // Add spacing for divs that contain significant content
        if let Some(class) = element.value().attr("class") {
            // Wikipedia-specific divs that should have spacing
            if class.contains("mw-parser-output")
                || class.contains("hatnote")
                || class.contains("dablink")
                || class.contains("shortdescription")
                || class.contains("sidebar")
                || class.contains("infobox")
            {
                return true;
            }

            // Skip spacing for styling/formatting divs
            if class.contains("noprint")
                || class.contains("thumb")
                || class.contains("caption")
                || class.contains("inline")
            {
                return false;
            }
        }

        // Check if div has significant text content (not just whitespace/styling)
        let text_content = element.text().collect::<String>();
        let trimmed = text_content.trim();

        // Add spacing if div has substantial text content
        trimmed.len() > 20 || trimmed.contains('\n')
    }
}
