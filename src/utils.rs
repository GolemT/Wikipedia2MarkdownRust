/// Extrahiert die Basis-URL (alles vor /wiki/)
pub fn get_base_url(full_url: &str) -> &str {
    // Genau wie im Original
    full_url.split("/wiki/").next().unwrap_or(full_url)
}

/// Macht relative URLs absolut
pub fn make_absolute_url(base_url: &str, image_url: &str) -> String {
    // Genau wie im Original
    if image_url.starts_with("//") {
        format!("https:{}", image_url)
    } else if image_url.starts_with("/") {
        format!("{}{}", base_url, image_url)
    } else {
        image_url.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_absolute_url() {
        assert_eq!(
            make_absolute_url("https://de.wikipedia.org", "/static/image.jpg"),
            "https://de.wikipedia.org/static/image.jpg"
        );

        assert_eq!(
            make_absolute_url(
                "https://de.wikipedia.org",
                "//upload.wikimedia.org/image.jpg"
            ),
            "https://upload.wikimedia.org/image.jpg"
        );

        assert_eq!(
            make_absolute_url("https://de.wikipedia.org", "https://example.com/image.jpg"),
            "https://example.com/image.jpg"
        );
    }

    #[test]
    fn test_get_base_url() {
        assert_eq!(
            get_base_url("https://de.wikipedia.org/wiki/Rust"),
            "https://de.wikipedia.org"
        );
    }
}
