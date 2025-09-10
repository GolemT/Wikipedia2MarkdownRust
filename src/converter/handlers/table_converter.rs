use crate::converter::{ConversionContext, ConverterRegistry};
use crate::error::Result;
use scraper::{ElementRef, Selector};
use std::io::Write;

pub struct TableConverter;

impl TableConverter {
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
        // Check if table has complex features
        let has_colspan_rowspan = element
            .select(&Selector::parse("td[colspan], td[rowspan], th[colspan], th[rowspan]").unwrap())
            .next()
            .is_some();

        let class = element.value().attr("class").unwrap_or("");

        // Different strategies for different table types with error handling
        let result = if class.contains("infobox") {
            // Infoboxes: Try to convert to key-value format
            self.convert_infobox(element, writer, context, registry)
        } else if class.contains("navbox") || class.contains("sidebar") {
            // Navigation boxes: Preserve as HTML (too complex for Markdown)
            writeln!(writer, "\n<!-- Navigation table preserved as HTML -->")?;
            writeln!(writer, "{}", element.html())?;
            writeln!(writer)?;
            Ok(())
        } else if has_colspan_rowspan {
            // Tables with spanning: Try smart conversion or preserve as HTML
            self.convert_spanning_table(element, writer, context, registry)
        } else {
            // Simple tables: convert to markdown
            self.convert_simple_table(element, writer, context)
        };

        if let Err(e) = result {
            eprintln!(
                "Warning: Failed to convert table, falling back to HTML: {}",
                e
            );
            writeln!(
                writer,
                "\n<!-- Table conversion failed, preserved as HTML -->"
            )?;
            writeln!(writer, "{}", element.html())?;
        }
        Ok(())
    }

    fn convert_simple_table(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
    ) -> Result<()> {
        context.in_table = true;

        writeln!(writer)?; // Blank line before table

        let tbody_selector = Selector::parse("tbody").unwrap();
        let tr_selector = Selector::parse("tr").unwrap();
        let th_selector = Selector::parse("th").unwrap();
        let td_selector = Selector::parse("td").unwrap();

        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut has_header = false;

        // Find tbody or use table directly
        let table_body = element.select(&tbody_selector).next().unwrap_or(*element);

        // Process each row
        for (row_idx, row) in table_body.select(&tr_selector).enumerate() {
            let mut cells: Vec<String> = Vec::new();

            // Check if this row has header cells
            let header_cells: Vec<_> = row.select(&th_selector).collect();
            let data_cells: Vec<_> = row.select(&td_selector).collect();

            if !header_cells.is_empty() && row_idx == 0 {
                has_header = true;
                // Process header cells
                for cell in header_cells {
                    let cell_text = cell.text().collect::<String>().trim().to_string();
                    cells.push(cell_text);
                }
            } else {
                // Process data cells
                for cell in data_cells {
                    let cell_text = cell.text().collect::<String>().trim().to_string();
                    cells.push(cell_text);
                }
            }

            if !cells.is_empty() {
                rows.push(cells);
            }
        }

        // Write the table
        if !rows.is_empty() {
            let max_cols = rows.iter().map(|row| row.len()).max().unwrap_or(0);

            // Write rows
            for (row_idx, row) in rows.iter().enumerate() {
                write!(writer, "|")?;
                for col_idx in 0..max_cols {
                    let cell_content = row.get(col_idx).map_or("", |s| s.as_str());
                    write!(writer, " {} |", cell_content)?;
                }
                writeln!(writer)?;

                // Add separator after header
                if row_idx == 0 && has_header {
                    write!(writer, "|")?;
                    for _ in 0..max_cols {
                        write!(writer, "---|")?;
                    }
                    writeln!(writer)?;
                }
            }
        }

        writeln!(writer)?; // Blank line after table
        context.in_table = false;
        Ok(())
    }

    fn convert_infobox(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        context: &mut ConversionContext,
        registry: &ConverterRegistry,
    ) -> Result<()> {
        writeln!(writer, "\n### Information")?;

        let tr_selector = Selector::parse("tr").unwrap();
        let th_selector = Selector::parse("th").unwrap();
        let td_selector = Selector::parse("td").unwrap();

        for row in element.select(&tr_selector) {
            let headers: Vec<_> = row.select(&th_selector).collect();
            let data_cells: Vec<_> = row.select(&td_selector).collect();

            // Handle key-value pairs (th + td)
            if headers.len() == 1 && data_cells.len() == 1 {
                let key = headers[0].text().collect::<String>().trim().to_string();
                let value_text = data_cells[0].text().collect::<String>().trim().to_string();
                if !key.is_empty() && !key.contains("colspan") && !value_text.is_empty() {
                    write!(writer, "**{}**: ", key)?;
                    context.in_table = true; // Suppress links breaking
                    if let Err(_e) = registry.convert_children(&data_cells[0], writer, context) {
                        // Fallback to plain text if conversion fails
                        write!(writer, "{}", value_text)?;
                    }
                    context.in_table = false;
                    writeln!(writer)?;
                }
            }
            // Handle section headers (single th spanning multiple columns)
            else if headers.len() == 1 && data_cells.is_empty() {
                let header_text = headers[0].text().collect::<String>().trim().to_string();
                if !header_text.is_empty() && header_text.len() > 3 {
                    writeln!(writer, "\n#### {}", header_text)?;
                }
            }
            // Handle two-column data (td + td)
            else if data_cells.len() == 2 && headers.is_empty() {
                let key = data_cells[0].text().collect::<String>().trim().to_string();
                let value_text = data_cells[1].text().collect::<String>().trim().to_string();
                if !key.is_empty() && !value_text.is_empty() && !key.contains(':') {
                    write!(writer, "**{}**: ", key)?;
                    context.in_table = true;
                    if let Err(_e) = registry.convert_children(&data_cells[1], writer, context) {
                        // Fallback to plain text if conversion fails
                        write!(writer, "{}", value_text)?;
                    }
                    context.in_table = false;
                    writeln!(writer)?;
                }
            }
            // Handle rows with only data cells (multiple td elements)
            else if !data_cells.is_empty() && headers.is_empty() {
                // Try to extract key-value from first two non-empty cells
                let non_empty_cells: Vec<_> = data_cells
                    .iter()
                    .filter(|cell| !cell.text().collect::<String>().trim().is_empty())
                    .collect();

                if non_empty_cells.len() >= 2 {
                    let key = non_empty_cells[0]
                        .text()
                        .collect::<String>()
                        .trim()
                        .to_string();
                    let value_text = non_empty_cells[1]
                        .text()
                        .collect::<String>()
                        .trim()
                        .to_string();
                    if !key.is_empty() && !value_text.is_empty() {
                        write!(writer, "**{}**: ", key)?;
                        context.in_table = true;
                        if let Err(_e) =
                            registry.convert_children(non_empty_cells[1], writer, context)
                        {
                            write!(writer, "{}", value_text)?;
                        }
                        context.in_table = false;
                        writeln!(writer)?;
                    }
                }
            }
        }

        writeln!(writer)?; // Blank line after infobox
        Ok(())
    }

    fn convert_spanning_table(
        &self,
        element: &ElementRef,
        writer: &mut dyn Write,
        _context: &mut ConversionContext,
        _registry: &ConverterRegistry,
    ) -> Result<()> {
        // For tables with colspan/rowspan, try to extract meaningful content
        // If too complex, fall back to HTML preservation

        let tr_selector = Selector::parse("tr").unwrap();
        let cell_selector = Selector::parse("th, td").unwrap();

        let mut total_cells = 0;
        let mut spanning_cells = 0;

        for row in element.select(&tr_selector) {
            for cell in row.select(&cell_selector) {
                total_cells += 1;
                if cell.value().attr("colspan").is_some() || cell.value().attr("rowspan").is_some()
                {
                    spanning_cells += 1;
                }
            }
        }

        // If more than 30% of cells span, it's too complex for meaningful conversion
        if spanning_cells as f32 / total_cells as f32 > 0.3 {
            writeln!(
                writer,
                "\n<!-- Complex spanning table preserved as HTML -->"
            )?;
            writeln!(writer, "{}", element.html())?;
            writeln!(writer)?;
        } else {
            // Try to convert by ignoring spanning and extracting content
            writeln!(writer, "\n**Table Content:**\n")?;

            for (row_idx, row) in element.select(&tr_selector).enumerate() {
                let mut row_content = Vec::new();

                for cell in row.select(&cell_selector) {
                    let cell_text = cell.text().collect::<String>().trim().to_string();
                    if !cell_text.is_empty() {
                        row_content.push(cell_text);
                    }
                }

                if !row_content.is_empty() {
                    if row_idx == 0 {
                        // First row as header
                        writeln!(writer, "**{}**", row_content.join(" | "))?;
                    } else {
                        writeln!(writer, "{}", row_content.join(" | "))?;
                    }
                }
            }
            writeln!(writer)?;
        }

        Ok(())
    }
}
