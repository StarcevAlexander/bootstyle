use crate::color::Color;
use crate::render::Render;

#[derive(Clone, Debug)]
/// A small colored counter or label.
pub struct Badge {
    text: String,
    color: Color,
    pill: bool,
}

impl Badge {
    /// A badge with text and color.
    pub fn new(text: impl Into<String>, color: Color) -> Self {
        Self {
            text: text.into(),
            color,
            pill: false,
        }
    }

    /// Renders as a rounded pill.
    pub fn pill(mut self, pill: bool) -> Self {
        self.pill = pill;
        self
    }
}

impl Render for Badge {
    fn render(&self) -> String {
        let mut classes = format!("badge text-bg-{}", self.color.suffix());
        if self.pill {
            classes.push_str(" rounded-pill");
        }
        format!("<span class=\"{classes}\">{}</span>", self.text)
    }
}
