/// Components render themselves into HTML.
pub trait Render {
    /// The HTML markup of the component.
    fn render(&self) -> String;
}
