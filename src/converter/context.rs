/// Context that is maintained during conversion
#[derive(Debug, Clone)]
pub struct ConversionContext {
    // === List state ===
    pub list_depth: usize,
    pub list_ordered: Vec<bool>,  // Stack: true = ordered list
    pub list_counter: Vec<usize>, // Counter for numbered lists

    // === Table state ===
    pub in_table: bool,
    #[allow(dead_code)]
    pub table_row: usize,
    #[allow(dead_code)]
    pub table_col: usize,

    // === Code state ===
    pub in_code_block: bool,
    #[allow(dead_code)]
    pub code_language: Option<String>,

    // === Image collection ===
    pub images: Vec<String>,

    // === URL-Handling ===
    pub base_url: String,
    #[allow(dead_code)]
    pub current_url: String,

    // === Warnings/Errors ===
    pub warnings: Vec<String>,

    // === Wikipedia-specific ===
    #[allow(dead_code)]
    pub in_infobox: bool,
    #[allow(dead_code)]
    pub in_navbox: bool,
    #[allow(dead_code)]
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
            skip_references: true,  // References are often too complex
        }
    }
}

impl ConversionContext {
    pub fn new(url: &str) -> Self {
        let base_url = crate::utils::get_base_url(url).to_string();

        Self {
            base_url,
            current_url: url.to_string(),
            ..Default::default()
        }
    }

    #[allow(dead_code)]
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    #[allow(dead_code)]
    pub fn add_image(&mut self, url: String) {
        if !self.images.contains(&url) {
            self.images.push(url);
        }
    }

    #[allow(dead_code)]
    pub fn enter_list(&mut self, ordered: bool) {
        self.list_depth += 1;
        self.list_ordered.push(ordered);
        if ordered {
            self.list_counter.push(1);
        }
    }

    #[allow(dead_code)]
    pub fn exit_list(&mut self) {
        if self.list_depth > 0 {
            self.list_depth -= 1;
            self.list_ordered.pop();
            if self.list_ordered.last() == Some(&true) {
                self.list_counter.pop();
            }
        }
    }

    #[allow(dead_code)]
    pub fn increment_list_counter(&mut self) {
        if let Some(counter) = self.list_counter.last_mut() {
            *counter += 1;
        }
    }

    #[allow(dead_code)]
    pub fn enter_table(&mut self) {
        self.in_table = true;
        self.table_row = 0;
        self.table_col = 0;
    }

    #[allow(dead_code)]
    pub fn exit_table(&mut self) {
        self.in_table = false;
    }

    #[allow(dead_code)]
    pub fn next_table_cell(&mut self) {
        self.table_col += 1;
    }

    #[allow(dead_code)]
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