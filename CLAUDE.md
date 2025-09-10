# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust-based Wikipedia to Markdown converter that uses a modular dispatcher-based architecture with comprehensive error handling. The project transforms Wikipedia articles into clean Markdown files with automatic image downloading, smart table handling, and robust fallback mechanisms.

## Common Development Commands

```bash
# Build the project
cargo build --release

# Run the converter on Wikipedia URLs
cargo run -- "https://en.wikipedia.org/wiki/Cat"
cargo run -- "https://en.wikipedia.org/wiki/Rust_(programming_language)"

# Run tests
cargo test

# Format code
cargo fmt

# Run clippy lints (all warnings should be clean)
cargo clippy

# Development with auto-reload
cargo install cargo-watch
cargo watch -x run
```

## Architecture

### Core Design Pattern: Modular Dispatcher Architecture

The project uses a **modular dispatcher pattern** to eliminate circular dependencies and provide comprehensive error handling. All HTML element conversion flows through the `ConverterRegistry`, which coordinates specialized handlers:

```
ConverterRegistry (Central Dispatcher)
    ↙    ↓    ↓    ↓    ↓    ↓    ↓    ↘
HeadingConverter ParagraphConverter ListConverter LinkConverter
TableConverter TextFormatConverter SpanConverter DivConverter
    ↑_________________________________↑
         (No direct connections)
```

### Key Components

1. **`ConverterRegistry`** (`src/converter/mod.rs`): Central dispatcher that routes HTML elements to appropriate handlers with fallback to raw HTML on conversion failures
2. **`ConversionContext`** (`src/converter/context.rs`): State object that tracks conversion state and collects warnings
3. **`WikiConverter`** (`src/lib.rs`): Main entry point with multiple content selector fallbacks and enhanced error handling
4. **`ImageHandler`** (`src/image_handler.rs`): Manages concurrent image downloading with error collection
5. **Individual Handlers** (`src/converter/handlers/`): Specialized converters for each HTML element type with fallback mechanisms

### Error Handling Strategy

The project implements **graceful degradation** throughout:

- **Primary Strategy**: Convert HTML elements to clean Markdown
- **Fallback Strategy**: Preserve original HTML when conversion fails
- **Ultimate Fallback**: Continue processing even if individual elements fail
- **No Panics**: All potential failure points have error handling

### Conversion Flow with Fallbacks

```
HTML Document → scraper → ConverterRegistry → Handler 
    ↓ (success)           ↓ (fallback)
Markdown Output      Raw HTML Output
    ↓
Final Markdown File (always generated)
```

## Key Files

- **`src/main.rs`**: CLI entry point, processes command line arguments
- **`src/lib.rs`**: Main `WikiConverter` with multiple content selector fallbacks
- **`src/converter/mod.rs`**: Central `ConverterRegistry` with element dispatch and error handling
- **`src/converter/context.rs`**: `ConversionContext` for state tracking and warning collection
- **`src/converter/handlers/*.rs`**: Individual element handlers with fallback mechanisms:
  - `heading_converter.rs`: H1-H6 elements with child conversion fallbacks
  - `paragraph_converter.rs`: Paragraph elements with error handling
  - `list_converter.rs`: UL/OL/LI elements with context management
  - `link_converter.rs`: Anchor tags with Wikipedia URL resolution
  - `table_converter.rs`: Complex table handling with classification system
  - `text_format_converter.rs`: Bold, italic, code formatting with fallbacks
  - `span_converter.rs`: Wikipedia-specific span handling
  - `div_converter.rs`: Block element spacing logic
  - `image_converter.rs`: Image collection for batch downloading
- **`src/error.rs`**: Error types using `thiserror`
- **`src/writer.rs`**: Writer abstraction (currently contains unused utility code)
- **`src/utils.rs`**: Utility functions for URL handling
- **`src/image_handler.rs`**: Concurrent image downloading with comprehensive error handling

## Development Notes

### Adding New Element Handlers

1. Create new handler in `src/converter/handlers/` following the pattern:
   ```rust
   pub struct NewConverter;
   impl NewConverter {
       pub fn new() -> Self { Self }
       pub fn convert(&self, element: &ElementRef, writer: &mut dyn Write, 
                     context: &mut ConversionContext, registry: &ConverterRegistry) -> Result<()> {
           // Implementation with error handling
           if let Err(e) = registry.convert_children(element, writer, context) {
               eprintln!("Warning: Failed to convert children, using fallback: {}", e);
               write!(writer, "{}", element.html())?;
           }
           Ok(())
       }
   }
   ```

2. Add to `ConverterRegistry::new()` initialization
3. Add match arm in `ConverterRegistry::convert()` method
4. Import in `src/converter/handlers/mod.rs`

### Error Handling Patterns

**Always use fallback patterns in handlers:**
```rust
// Good - with fallback
if let Err(e) = registry.convert_children(element, writer, context) {
    eprintln!("Warning: Failed to convert, using fallback: {}", e);
    write!(writer, "{}", element.html())?;
}

// Avoid - can cause conversion failure
registry.convert_children(element, writer, context)?;
```

### Writer Pattern

The project uses direct streaming to output instead of string concatenation for memory efficiency:

```rust
// Use this pattern
write!(writer, "# {}", title)?;
if let Err(e) = self.convert_children(element, writer, context) {
    write!(writer, "{}", element.html())?;
}

// Not this
let mut result = String::new();
result.push_str(&format!("# {}", title));
```

### Context Usage

The `ConversionContext` tracks state that affects rendering:
- List depth and numbering for proper indentation  
- Table mode (changes link rendering to avoid breaking table syntax)
- Code block mode (preserves whitespace)
- Image collection for batch downloading
- Warning collection for user feedback
- Wikipedia-specific state (infobox, navbox, etc.)

### Table Conversion Strategy

The table converter uses intelligent classification:
1. **Infoboxes**: Convert to key-value format under `### Information` headers
2. **Navigation boxes**: Preserve as HTML with comments
3. **Simple tables**: Convert to Markdown table format
4. **Complex tables** (with colspan/rowspan): Analyze complexity and fallback to HTML if too complex
5. **Error fallback**: Always preserve as HTML with warning comments

### Testing

The project includes unit tests for context management. Run tests with:

```bash
cargo test
```

Test with real Wikipedia pages:
```bash
cargo run https://en.wikipedia.org/wiki/Cat
cargo run https://en.wikipedia.org/wiki/Rust_(programming_language)
```

## Binary Configuration

The project builds a binary named `wiki_converter` (defined in `Cargo.toml`). The main crate is named `wikipedia_converter` following Rust naming conventions.

## Dependencies

- `reqwest`: HTTP client for fetching Wikipedia pages and images
- `tokio`: Async runtime for concurrent operations
- `scraper`: HTML parsing and CSS selector support  
- `thiserror`: Structured error handling
- `percent-encoding`: URL encoding utilities

## Dead Code Annotations

Several utility structures contain `#[allow(dead_code)]` annotations:

- **`MarkdownWriter` enum**: Designed for writer abstraction but current code uses `File` directly
- **`MarkdownFormatter` methods**: Created for manual formatting but converters write directly
- **`ConversionContext` fields/methods**: Built for sophisticated tracking but not all features used yet
- **`TextFormat` enum**: Created for formatter but not used in current conversion flow

These are preserved for future extensibility and should not be removed.

## Code Quality

- **All clippy warnings resolved**: Code follows Rust best practices
- **Comprehensive error handling**: No panics, graceful degradation everywhere
- **Performance optimized**: Uses efficient iterators and concurrent image downloading
- **Memory efficient**: Streaming output instead of string concatenation
- **Maintainable**: Clear separation of concerns with modular architecture
- to memorize