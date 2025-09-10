pub mod context;
pub mod handlers;

pub use context::ConversionContext;
use handlers::{
    DivConverter, HeadingConverter, ImageConverter, LinkConverter, ListConverter,
    ParagraphConverter, SpanConverter, TableConverter, TextFormatConverter,
};

use crate::error::Result;
use scraper::ElementRef;
use std::io::Write;

/// Central registry that knows all element handlers
pub struct ConverterRegistry {
    heading_converter: HeadingConverter,
    image_converter: ImageConverter,
    paragraph_converter: ParagraphConverter,
    list_converter: ListConverter,
    link_converter: LinkConverter,
    text_format_converter: TextFormatConverter,
    table_converter: TableConverter,
    span_converter: SpanConverter,
    div_converter: DivConverter,
}

impl ConverterRegistry {
    pub fn new() -> Self {
        Self {
            heading_converter: HeadingConverter::new(),
            image_converter: ImageConverter::new(),
            paragraph_converter: ParagraphConverter::new(),
            list_converter: ListConverter::new(),
            link_converter: LinkConverter::new(),
            text_format_converter: TextFormatConverter::new(),
            table_converter: TableConverter::new(),
            span_converter: SpanConverter::new(),
            div_converter: DivConverter::new(),
        }
    }

    /// Main entry point for conversion
    pub fn convert(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
    ) -> Result<()> {
        // Skip excluded elements entirely
        if self.should_exclude_element(element) {
            return Ok(()); // Skip this element and its children
        }
        // Dispatch based on element name with fallback to HTML on error
        let result = match element.value().name() {
            // Structural elements
            "p" => self
                .paragraph_converter
                .convert(element, writer, context, self),
            "div" => self.div_converter.convert(element, writer, context, self),
            "section" => self.convert_children(element, writer, context),
            "article" => self.convert_children(element, writer, context),

            // Lists
            "ul" => self
                .list_converter
                .convert_list(element, writer, context, self, false),
            "ol" => self
                .list_converter
                .convert_list(element, writer, context, self, true),
            "li" => self
                .list_converter
                .convert_list_item(element, writer, context, self),

            // Headings
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => self
                .heading_converter
                .convert(element, writer, context, self),

            // Links and images
            "a" => self.link_converter.convert(element, writer, context, self),
            "img" => self.image_converter.convert(element, writer, context),

            // Formatting
            "strong" | "b" => self
                .text_format_converter
                .convert_bold(element, writer, context, self),
            "em" | "i" => self
                .text_format_converter
                .convert_italic(element, writer, context, self),
            "code" => self
                .text_format_converter
                .convert_code(element, writer, context, self),
            "pre" => self
                .text_format_converter
                .convert_code_block(element, writer, context, self),
            "blockquote" => self
                .text_format_converter
                .convert_blockquote(element, writer, context, self),

            // Tables
            "table" => self.table_converter.convert(element, writer, context, self),

            // Special Wikipedia elements
            "span" => self.span_converter.convert(element, writer, context, self),
            "sup" => self
                .text_format_converter
                .convert_superscript(element, writer, context, self),
            "sub" => self
                .text_format_converter
                .convert_subscript(element, writer, context, self),

            // Ignore these
            "script" | "style" | "noscript" => Ok(()),

            // Default: convert children only
            _ => self.convert_children(element, writer, context),
        };

        // Fallback to raw HTML if conversion fails
        if let Err(e) = result {
            eprintln!(
                "Warning: Conversion failed for element '{}', falling back to HTML: {}",
                element.value().name(),
                e
            );
            write!(writer, "{}", element.html())?;
        }

        Ok(())
    }

    /// Converts all children of an element
    pub fn convert_children(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
    ) -> Result<()> {
        let children: Vec<_> = element.children().collect();

        for (i, child) in children.iter().enumerate() {
            match child.value() {
                scraper::node::Node::Text(text) => {
                    let text_content = text.to_string();

                    if !text_content.trim().is_empty() {
                        write!(writer, "{}", text_content)?;
                    }
                }
                scraper::node::Node::Element(_) => {
                    if let Some(child_element) = ElementRef::wrap(*child) {
                        // Skip excluded elements during child conversion
                        if self.should_exclude_element(&child_element) {
                            continue;
                        }

                        let is_inline_element = self.is_inline_element(&child_element);
                        let prev_is_text = i > 0
                            && matches!(children[i - 1].value(), scraper::node::Node::Text(_));
                        let next_is_text = i + 1 < children.len()
                            && matches!(children[i + 1].value(), scraper::node::Node::Text(_));

                        // Add space before inline elements if previous is text and doesn't end with space
                        if is_inline_element
                            && prev_is_text
                            && let scraper::node::Node::Text(prev_text) = children[i - 1].value()
                            && !prev_text.ends_with(' ')
                            && !prev_text.ends_with('\n')
                        {
                            write!(writer, " ")?;
                        }

                        // Convert the element
                        self.convert(&child_element, writer, context)?;

                        // Add space after inline elements if next is text and doesn't start with space/punctuation
                        if is_inline_element
                            && next_is_text
                            && let scraper::node::Node::Text(next_text) = children[i + 1].value()
                            && !next_text.starts_with(' ')
                            && !next_text.starts_with('\n')
                            && !next_text.starts_with(',')
                            && !next_text.starts_with('.')
                            && !next_text.starts_with('!')
                            && !next_text.starts_with('?')
                            && !next_text.starts_with(';')
                            && !next_text.starts_with(':')
                        {
                            write!(writer, " ")?;
                        }
                    }
                }
                _ => {} // Ignore comments, etc.
            }
        }
        Ok(())
    }

    /// Checks if an element is an inline element that needs spacing
    fn is_inline_element(&self, element: &ElementRef) -> bool {
        matches!(
            element.value().name(),
            "a" | "strong" | "b" | "em" | "i" | "code" | "sup" | "sub"
        )
    }

    /// Check if an element should be excluded based on exclude selectors
    fn should_exclude_element(&self, element: &ElementRef) -> bool {
        let tag_name = element.value().name();
        let class = element.value().attr("class").unwrap_or("");
        let id = element.value().attr("id").unwrap_or("");
        let _role = element.value().attr("role").unwrap_or("");

        // Define exclusion patterns (conservative subset - only skip clearly non-content elements)
        const CONVERTER_EXCLUDE_PATTERNS: &[&str] = &[
            // Basic structural elements that should be completely skipped
            "script",
            "style",
            "noscript",
            // Clear navigation elements
            "nav",
            // Wikipedia specific navigation that we know is not content
            ".navbox",
            ".mbox",
            ".ambox",
            ".tmbox",
            "#toc",
            ".printfooter",
            ".vector-menu",
            ".vector-dropdown",
            ".vector-search-box",
            // Clear non-content
            ".ad",
            ".advertisement",
        ];

        for exclude_pattern in CONVERTER_EXCLUDE_PATTERNS {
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
            } else {
                // Tag selector
                if tag_name == *exclude_pattern {
                    return true;
                }
            }
        }

        false
    }
}
