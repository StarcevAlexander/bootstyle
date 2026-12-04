use crate::render::Render;

#[derive(Clone, Debug)]
/// A single-line text input.
pub struct Input {
    label: String,
    name: String,
    placeholder: String,
    value: String,
    floating: bool,
    disabled: bool,
}

impl Input {
    /// An input with label and placeholder.
    pub fn new(label: impl Into<String>, placeholder: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            name: String::new(),
            placeholder: placeholder.into(),
            value: String::new(),
            floating: false,
            disabled: false,
        }
    }

    /// Sets the form name.
    /// Sets the form name.
    /// Sets the form name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Sets the initial value.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Uses the floating-label style.
    /// Uses the floating-label style.
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }

    /// Disables the input.
    /// Disables the select.
    /// Disables the checkbox.
    /// Disables the switch.
    /// Disables the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Render for Input {
    fn render(&self) -> String {
        let name_attr = if self.name.is_empty() {
            String::new()
        } else {
            format!(" name=\"{}\"", self.name)
        };
        let value_attr = if self.value.is_empty() {
            String::new()
        } else {
            format!(" value=\"{}\"", self.value)
        };
        let disabled_attr = if self.disabled { " disabled" } else { "" };
        if self.floating {
            format!(
                "<div class=\"form-floating mb-3\"><input type=\"text\" class=\"form-control\" placeholder=\"{placeholder}\"{name_attr}{value_attr}{disabled_attr}><label>{}</label></div>",
                self.label,
                placeholder = self.placeholder
            )
        } else {
            format!(
                "<div class=\"mb-3\"><label class=\"form-label\">{}</label><input type=\"text\" class=\"form-control\" placeholder=\"{placeholder}\"{name_attr}{value_attr}{disabled_attr}></div>",
                self.label,
                placeholder = self.placeholder
            )
        }
    }
}

#[derive(Clone, Debug)]
/// A dropdown select.
pub struct Select {
    label: String,
    options: Vec<String>,
    name: String,
    disabled: bool,
}

impl Select {
    /// A select with label and options.
    pub fn new(
        label: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            name: String::new(),
            disabled: false,
        }
    }

    /// Sets the form name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Disables the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Render for Select {
    fn render(&self) -> String {
        let disabled_attr = if self.disabled { " disabled" } else { "" };
        let mut out = format!(
            "<div class=\"mb-3\"><label class=\"form-label\">{}</label><select class=\"form-select\"{disabled_attr}>",
            self.label
        );
        for option in &self.options {
            out.push_str(&format!("<option>{option}</option>"));
        }
        out.push_str("</select></div>");
        out
    }
}

#[derive(Clone, Debug)]
/// A checkbox input.
pub struct Checkbox {
    label: String,
    checked: bool,
    disabled: bool,
    inline: bool,
}

impl Checkbox {
    /// A checkbox with the label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            checked: false,
            disabled: false,
            inline: false,
        }
    }

    /// Sets the initial state.
    /// Sets the initial state.
    /// Sets the initial state.
    /// Sets the initial state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lays out inline with others.
    /// Lays out inline with others.
    /// Lays out inline with others.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }
}

impl Render for Checkbox {
    fn render(&self) -> String {
        let checked_attr = if self.checked { " checked" } else { "" };
        let disabled_attr = if self.disabled { " disabled" } else { "" };
        let wrapper = if self.inline {
            "form-check form-check-inline"
        } else {
            "form-check"
        };
        format!(
            "<div class=\"{wrapper}\"><input class=\"form-check-input\" type=\"checkbox\"{checked_attr}{disabled_attr}><label class=\"form-check-label\">{}</label></div>",
            self.label
        )
    }
}

#[derive(Clone, Debug)]
/// A radio option input.
pub struct Radio {
    group: String,
    value: String,
    label: String,
    checked: bool,
    inline: bool,
}

impl Radio {
    /// A radio option in a named group with a value and label.
    pub fn new(
        group: impl Into<String>,
        value: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            group: group.into(),
            value: value.into(),
            label: label.into(),
            checked: false,
            inline: false,
        }
    }

    /// Sets the initial state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Lays out inline with others.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }
}

impl Render for Radio {
    fn render(&self) -> String {
        let checked_attr = if self.checked { " checked" } else { "" };
        let wrapper = if self.inline {
            "form-check form-check-inline"
        } else {
            "form-check"
        };
        format!(
            "<div class=\"{wrapper}\"><input class=\"form-check-input\" type=\"radio\" name=\"{}\" value=\"{}\"{checked_attr}><label class=\"form-check-label\">{}</label></div>",
            self.group, self.value, self.label
        )
    }
}

#[derive(Clone, Debug)]
/// A switch-styled checkbox.
pub struct Switch {
    label: String,
    checked: bool,
    disabled: bool,
}

impl Switch {
    /// A switch with the label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            checked: false,
            disabled: false,
        }
    }

    /// Sets the initial state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Render for Switch {
    fn render(&self) -> String {
        let checked_attr = if self.checked { " checked" } else { "" };
        let disabled_attr = if self.disabled { " disabled" } else { "" };
        format!(
            "<div class=\"form-check form-switch\"><input class=\"form-check-input\" type=\"checkbox\" role=\"switch\"{checked_attr}{disabled_attr}><label class=\"form-check-label\">{}</label></div>",
            self.label
        )
    }
}

#[derive(Clone, Debug)]
/// A range slider input.
pub struct Range {
    name: String,
    min: i64,
    max: i64,
    value: i64,
}

impl Range {
    /// A range with the form name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            min: 0,
            max: 100,
            value: 50,
        }
    }

    /// Sets the value range.
    /// Sets the value range.
    pub fn range(mut self, min: i64, max: i64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Sets the initial value.
    /// Sets the initial value.
    pub fn value(mut self, value: i64) -> Self {
        self.value = value;
        self
    }
}

impl Render for Range {
    fn render(&self) -> String {
        format!(
            "<div class=\"mb-3\"><label class=\"form-label\">{}</label><input type=\"range\" class=\"form-range\" name=\"{}\" min=\"{}\" max=\"{}\" value=\"{}\"></div>",
            self.name, self.name, self.min, self.max, self.value
        )
    }
}
