use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

/// Wrapper to unify different writer types
#[allow(dead_code)]
pub enum MarkdownWriter {
    File(File),
    Buffer(Vec<u8>),
    #[cfg(test)]
    Mock(Vec<u8>),
}

impl MarkdownWriter {
    #[allow(dead_code)]
    pub fn new_file(path: &Path) -> io::Result<Self> {
        Ok(MarkdownWriter::File(File::create(path)?))
    }

    #[allow(dead_code)]
    pub fn new_buffer() -> Self {
        MarkdownWriter::Buffer(Vec::new())
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub fn new_mock() -> Self {
        MarkdownWriter::Mock(Vec::new())
    }

    // pub fn into_string(self) -> Result<String, std::string::FromUtf8Error> {
    //     match self {
    //         MarkdownWriter::Buffer(buf) | MarkdownWriter::Mock(buf) => {
    //             String::from_utf8(buf)
    //         },
    //         _ => panic!("Cannot convert file writer to string"),
    //     }
    // }
}

impl Write for MarkdownWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            MarkdownWriter::File(f) => f.write(buf),
            MarkdownWriter::Buffer(b) => b.write(buf),
            #[cfg(test)]
            MarkdownWriter::Mock(m) => m.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            MarkdownWriter::File(f) => f.flush(),
            _ => Ok(()),
        }
    }
}

/// Helper für Markdown-spezifische Formatierung
pub struct MarkdownFormatter<'a> {
    pub(crate) writer: &'a mut dyn Write,
    #[allow(dead_code)]
    context: FormatterContext,
}

#[allow(dead_code)]
pub struct FormatterContext {
    pub list_depth: usize,
    pub in_table: bool,
    pub in_code_block: bool,
}

impl<'a> MarkdownFormatter<'a> {
    pub fn new(writer: &'a mut dyn Write) -> Self {
        Self {
            writer,
            context: FormatterContext {
                list_depth: 0,
                in_table: false,
                in_code_block: false,
            },
        }
    }

    /// Writes a header with correct number of #
    #[allow(dead_code)]
    pub fn write_header(&mut self, level: usize, text: &str) -> io::Result<()> {
        let hashes = "#".repeat(level.min(6));
        writeln!(self.writer, "{} {}\n", hashes, text)
    }

    /// Writes a list item with correct indentation
    #[allow(dead_code)]
    pub fn write_list_item(
        &mut self,
        text: &str,
        ordered: bool,
        number: Option<usize>,
    ) -> io::Result<()> {
        let indent = "  ".repeat(self.context.list_depth);

        if ordered {
            writeln!(self.writer, "{}{}. {}", indent, number.unwrap_or(1), text)
        } else {
            writeln!(self.writer, "{}* {}", indent, text)
        }
    }

    /// Writes a link
    #[allow(dead_code)]
    pub fn write_link(&mut self, text: &str, url: &str) -> io::Result<()> {
        if self.context.in_table {
            // In Tabellen keine Markdown-Links (können Format brechen)
            write!(self.writer, "{}", text)
        } else {
            write!(self.writer, "[{}]({})", text, url)
        }
    }

    /// Writes an image
    #[allow(dead_code)]
    pub fn write_image(&mut self, alt: &str, path: &str) -> io::Result<()> {
        writeln!(self.writer, "![{}]({})", alt, path)
    }

    /// Writes formatted text
    #[allow(dead_code)]
    pub fn write_formatted(&mut self, text: &str, format: TextFormat) -> io::Result<()> {
        match format {
            TextFormat::Bold => write!(self.writer, "**{}**", text),
            TextFormat::Italic => write!(self.writer, "*{}*", text),
            TextFormat::Strikethrough => write!(self.writer, "~~{}~~", text),
            TextFormat::Code => write!(self.writer, "`{}`", text),
            TextFormat::Plain => write!(self.writer, "{}", text),
        }
    }

    /// Starts a code block
    #[allow(dead_code)]
    pub fn start_code_block(&mut self, language: Option<&str>) -> io::Result<()> {
        self.context.in_code_block = true;
        writeln!(self.writer, "```{}", language.unwrap_or(""))
    }

    /// Ends a code block
    #[allow(dead_code)]
    pub fn end_code_block(&mut self) -> io::Result<()> {
        self.context.in_code_block = false;
        writeln!(self.writer, "```")
    }

    /// Helper for table headers
    #[allow(dead_code)]
    pub fn write_table_separator(&mut self, columns: usize) -> io::Result<()> {
        write!(self.writer, "|")?;
        for _ in 0..columns {
            write!(self.writer, "---|")?;
        }
        writeln!(self.writer)
    }
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum TextFormat {
    Bold,
    Italic,
    Strikethrough,
    Code,
    Plain,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_formatter() {
        let mut buffer = Vec::new();
        let mut formatter = MarkdownFormatter::new(&mut buffer);

        formatter.write_header(1, "Test").unwrap();
        formatter.write_list_item("Item 1", false, None).unwrap();
        formatter
            .write_link("Google", "https://google.com")
            .unwrap();

        let result = String::from_utf8(buffer).unwrap();
        assert!(result.contains("# Test"));
        assert!(result.contains("* Item 1"));
        assert!(result.contains("[Google](https://google.com)"));
    }
}
