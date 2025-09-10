/// Kontext der während der Konvertierung mitgeführt wird
#[derive(Debug, Clone)]
pub struct ConversionContext {
    // === Listen-Zustand ===
    pub list_depth: usize,
    pub list_ordered: Vec<bool>,  // Stack: true = ordered list
    pub list_counter: Vec<usize>, // Zähler für nummerierte Listen

    // === Tabellen-Zustand ===
    pub in_table: bool,
    pub table_row: usize,
    pub table_col: usize,

    // === Code-Zustand ===
    pub in_code_block: bool,
    pub code_language: Option<String>,

    // === Bilder sammeln ===
    pub images: Vec<String>,

    // === URL-Handling ===
    pub base_url: String,
    pub current_url: String,

    // === Warnings/Errors ===
    pub warnings: Vec<String>,

    // === Wikipedia-spezifisch ===
    pub in_infobox: bool,
    pub in_navbox: bool,
    pub skip_references: bool,
}

impl Default for ConversionContext {
    fn default() -> Self {
        Self {
            list_depth: 0,
            list_ordered: Vec::new(),
            list_counter: Vec::new(),
            in_table: false,
            table_row: 0,
            table_col: 0,
            in_code_block: false,
            code_language: None,
            images: Vec::new(),
            base_url: String::from("https://de.wikipedia.org"),
            current_url: String::new(),
            warnings: Vec::new(),
            in_infobox: false,
            in_navbox: false,
            skip_references: true,  // Referenzen sind oft zu komplex
        }
    }
}

impl ConversionContext {
    pub fn new(url: &str) -> Self {
        let base_url = url.split("/wiki/")
            .next()
            .unwrap_or("https://de.wikipedia.org")
            .to_string();

        Self {
            base_url,
            current_url: url.to_string(),
            ..Default::default()
        }
    }

    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    pub fn add_image(&mut self, url: String) {
        if !self.images.contains(&url) {
            self.images.push(url);
        }
    }

    pub fn enter_list(&mut self, ordered: bool) {
        self.list_depth += 1;
        self.list_ordered.push(ordered);
        if ordered {
            self.list_counter.push(1);
        }
    }

    pub fn exit_list(&mut self) {
        if self.list_depth > 0 {
            self.list_depth -= 1;
            self.list_ordered.pop();
            if self.list_ordered.last() == Some(&true) {
                self.list_counter.pop();
            }
        }
    }

    pub fn increment_list_counter(&mut self) {
        if let Some(counter) = self.list_counter.last_mut() {
            *counter += 1;
        }
    }

    pub fn enter_table(&mut self) {
        self.in_table = true;
        self.table_row = 0;
        self.table_col = 0;
    }

    pub fn exit_table(&mut self) {
        self.in_table = false;
    }

    pub fn next_table_cell(&mut self) {
        self.table_col += 1;
    }

    pub fn next_table_row(&mut self) {
        self.table_row += 1;
        self.table_col = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_context() {
        let mut ctx = ConversionContext::default();

        ctx.enter_list(false);
        assert_eq!(ctx.list_depth, 1);
        assert_eq!(ctx.list_ordered.last(), Some(&false));

        ctx.enter_list(true);
        assert_eq!(ctx.list_depth, 2);
        assert_eq!(ctx.list_ordered.last(), Some(&true));
        assert_eq!(ctx.list_counter.len(), 1);

        ctx.exit_list();
        assert_eq!(ctx.list_depth, 1);

        ctx.exit_list();
        assert_eq!(ctx.list_depth, 0);
    }
}