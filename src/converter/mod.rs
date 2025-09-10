pub mod context;
pub mod handlers;

pub use context::ConversionContext;

use std::io::Write;
use scraper::ElementRef;
use crate::error::Result;

/// Zentrale Registry die alle Element-Handler kennt
pub struct ConverterRegistry {
    // Keine HashMap mehr, sondern direkte Methoden-Dispatch
    // für bessere Performance und Compile-Time Checks
}

impl ConverterRegistry {
    pub fn new() -> Self {
        Self {}
    }

    /// Haupteinstiegspunkt für die Konvertierung
    pub fn convert(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        // Dispatch basierend auf Element-Name
        match element.value().name() {
            // Strukturelle Elemente
            "p" => self.convert_paragraph(element, writer, context),
            "div" => self.convert_children(element, writer, context),
            "section" => self.convert_children(element, writer, context),
            "article" => self.convert_children(element, writer, context),

            // Listen
            "ul" => self.convert_list(element, writer, context, false),
            "ol" => self.convert_list(element, writer, context, true),
            "li" => self.convert_list_item(element, writer, context),

            // Überschriften
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.convert_heading(element, writer, context)
            },

            // Links und Bilder
            "a" => self.convert_link(element, writer, context),
            "img" => self.convert_image(element, writer, context),

            // Formatierung
            "strong" | "b" => self.convert_bold(element, writer, context),
            "em" | "i" => self.convert_italic(element, writer, context),
            "code" => self.convert_code(element, writer, context),
            "pre" => self.convert_code_block(element, writer, context),
            "blockquote" => self.convert_blockquote(element, writer, context),

            // Tabellen
            "table" => self.convert_table(element, writer, context),

            // Spezielle Wikipedia-Elemente
            "span" => self.handle_span(element, writer, context),
            "sup" => self.convert_superscript(element, writer, context),
            "sub" => self.convert_subscript(element, writer, context),

            // Ignoriere diese
            "script" | "style" | "noscript" => Ok(()),

            // Default: Nur Kinder konvertieren
            _ => self.convert_children(element, writer, context),
        }
    }

    /// Konvertiert alle Kinder eines Elements
    fn convert_children(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        for child in element.children() {
            match child.value() {
                scraper::node::Node::Text(text) => {
                    // Text direkt schreiben (mit Escaping wenn nötig)
                    let cleaned = if context.in_code_block {
                        text.to_string()
                    } else {
                        text.trim().to_string()
                    };
                    if !cleaned.is_empty() {
                        write!(writer, "{}", cleaned)?;
                    }
                },
                scraper::node::Node::Element(_) => {
                    if let Some(child_element) = ElementRef::wrap(child) {
                        // Rekursiv konvertieren
                        self.convert(&child_element, writer, context)?;
                    }
                },
                _ => {} // Comments, etc. ignorieren
            }
        }
        Ok(())
    }

    // === Konkrete Konverter-Methoden ===

    fn convert_paragraph(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        writeln!(writer)?; // Leerzeile vor Paragraph
        self.convert_children(element, writer, context)?;
        writeln!(writer)?; // Leerzeile nach Paragraph
        Ok(())
    }

    fn convert_heading(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        let level = element.value().name().chars().nth(1)
            .and_then(|c| c.to_digit(10))
            .unwrap_or(1) as usize;

        writeln!(writer)?;
        write!(writer, "{} ", "#".repeat(level))?;
        self.convert_children(element, writer, context)?;
        writeln!(writer)?;
        Ok(())
    }

    fn convert_list(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        ordered: bool
    ) -> Result<()> {
        context.list_depth += 1;
        context.list_ordered.push(ordered);

        if ordered {
            context.list_counter.push(1);
        }

        writeln!(writer)?;
        self.convert_children(element, writer, context)?;

        context.list_depth -= 1;
        context.list_ordered.pop();
        if ordered {
            context.list_counter.pop();
        }

        Ok(())
    }

    fn convert_list_item(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        let indent = "  ".repeat(context.list_depth.saturating_sub(1));

        if context.list_ordered.last() == Some(&true) {
            let counter = context.list_counter.last_mut().unwrap();
            write!(writer, "{}{}. ", indent, counter)?;
            *counter += 1;
        } else {
            write!(writer, "{}* ", indent)?;
        }

        self.convert_children(element, writer, context)?;
        writeln!(writer)?;
        Ok(())
    }

    fn convert_link(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        let href = element.value().attr("href").unwrap_or("#");
        let text = element.text().collect::<String>();

        // Wikipedia-interne Links anpassen
        let full_url = if href.starts_with("/wiki/") {
            format!("https://de.wikipedia.org{}", href)
        } else {
            href.to_string()
        };

        if context.in_table {
            // In Tabellen nur Text (Links können Tabellen brechen)
            write!(writer, "{}", text)?;
        } else {
            write!(writer, "[{}]({})", text, full_url)?;
        }

        Ok(())
    }

    fn convert_image(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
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

    fn convert_bold(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        write!(writer, "**")?;
        self.convert_children(element, writer, context)?;
        write!(writer, "**")?;
        Ok(())
    }

    fn convert_italic(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        write!(writer, "*")?;
        self.convert_children(element, writer, context)?;
        write!(writer, "*")?;
        Ok(())
    }

    fn convert_code(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        write!(writer, "`")?;
        self.convert_children(element, writer, context)?;
        write!(writer, "`")?;
        Ok(())
    }

    fn convert_code_block(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        context.in_code_block = true;
        writeln!(writer, "```")?;
        self.convert_children(element, writer, context)?;
        writeln!(writer, "```")?;
        context.in_code_block = false;
        Ok(())
    }

    fn convert_blockquote(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        writeln!(writer)?;
        for line in element.text().collect::<String>().lines() {
            writeln!(writer, "> {}", line)?;
        }
        writeln!(writer)?;
        Ok(())
    }

    fn convert_table(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        // Komplexe Tabellen als HTML belassen
        let has_colspan_rowspan = element
            .select(&scraper::Selector::parse("td[colspan], td[rowspan], th[colspan], th[rowspan]").unwrap())
            .next()
            .is_some();

        if has_colspan_rowspan {
            // Als HTML belassen
            writeln!(writer, "\n<!-- Komplexe Tabelle - als HTML belassen -->")?;
            writeln!(writer, "{}", element.html())?;
            writeln!(writer)?;
        } else {
            // Einfache Tabelle konvertieren
            context.in_table = true;
            // TODO: Implementiere einfache Tabellen-Konvertierung
            writeln!(writer, "\n[Tabelle - Konvertierung noch nicht implementiert]\n")?;
            context.in_table = false;
        }
        Ok(())
    }

    fn handle_span(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        // Wikipedia nutzt viele spans für Styling - meist ignorieren
        if let Some(class) = element.value().attr("class") {
            if class.contains("mw-editsection") {
                // Edit-Links ignorieren
                return Ok(());
            }
        }
        self.convert_children(element, writer, context)
    }

    fn convert_superscript(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        write!(writer, "^")?;
        self.convert_children(element, writer, context)?;
        Ok(())
    }

    fn convert_subscript(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext
    ) -> Result<()> {
        write!(writer, "~")?;
        self.convert_children(element, writer, context)?;
        Ok(())
    }
}