#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// The Bootstrap theme palette.
pub enum Color {
    /// The accent color.
    Primary,
    /// The secondary color.
    Secondary,
    /// The success green.
    Success,
    /// The danger red.
    Danger,
    /// The warning amber.
    Warning,
    /// The info blue.
    Info,
    /// The light gray.
    Light,
    /// The dark gray.
    Dark,
}

impl Color {
    /// The theme suffix used in CSS classes.
    pub fn suffix(self) -> &'static str {
        match self {
            Color::Primary => "primary",
            Color::Secondary => "secondary",
            Color::Success => "success",
            Color::Danger => "danger",
            Color::Warning => "warning",
            Color::Info => "info",
            Color::Light => "light",
            Color::Dark => "dark",
        }
    }
}
