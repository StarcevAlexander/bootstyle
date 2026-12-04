use crate::render::Render;

#[derive(Clone, Debug)]
/// One item of a list group.
pub struct ListGroupItem {
    text: String,
    active: bool,
    disabled: bool,
}

#[derive(Clone, Debug, Default)]
/// A bordered flexible list.
pub struct ListGroup {
    items: Vec<ListGroupItem>,
    flush: bool,
}

impl ListGroup {
    /// An empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a plain item.
    pub fn item(mut self, text: impl Into<String>) -> Self {
        self.items.push(ListGroupItem {
            text: text.into(),
            active: false,
            disabled: false,
        });
        self
    }

    /// Adds an active item.
    pub fn active(mut self, text: impl Into<String>) -> Self {
        self.items.push(ListGroupItem {
            text: text.into(),
            active: true,
            disabled: false,
        });
        self
    }

    /// Adds a disabled item.
    pub fn disabled(mut self, text: impl Into<String>) -> Self {
        self.items.push(ListGroupItem {
            text: text.into(),
            active: false,
            disabled: true,
        });
        self
    }

    /// Removes outer borders.
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }
}

impl Render for ListGroup {
    fn render(&self) -> String {
        let mut classes = String::from("list-group");
        if self.flush {
            classes.push_str(" list-group-flush");
        }
        let mut out = format!("<ul class=\"{classes}\">");
        for item in &self.items {
            let mut classes = String::from("list-group-item");
            if item.active {
                classes.push_str(" active");
            }
            if item.disabled {
                classes.push_str(" disabled");
            }
            out.push_str(&format!(
                "<li class=\"{classes}\" aria-current=\"{}\">{}</li>",
                if item.active { "true" } else { "false" },
                item.text
            ));
        }
        out.push_str("</ul>");
        out
    }
}
