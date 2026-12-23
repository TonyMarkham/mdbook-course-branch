use crate::{
    constants::KEEP_STYLE,
    utils::{escape_html, fence},
};

/// The numbered instructions in a block.
#[derive(Default)]
pub(crate) struct Steps {
    pub(crate) html: String,
    count: usize,
}

impl Steps {
    pub(crate) fn tell(mut self, text: &str) -> Self {
        self.count += 1;
        self.html.push_str(&format!(
            "<p class=\"course-do\"><span class=\"course-number\">{}</span><span>{text}</span></p>\n",
            self.count
        ));
        self
    }

    /// Code the student leaves alone gets no copy
    /// button. The copy button uses `data-code`, because the page's scripts
    /// change the code that is shown.
    pub(crate) fn show(mut self, style: &str, path: &str, lines: &[String]) -> Self {
        let code = if style == KEEP_STYLE {
            String::new()
        } else {
            format!(" data-code=\"{}\"", escape_html(&lines.join("\n")))
        };
        self.html.push_str(&format!(
            "<div class=\"course-code {style}\"{code}>\n\n{}\n\n</div>\n",
            fence(path, lines)
        ));
        self
    }
}
