#![deny(missing_docs)]

//! Bootstrap-style HTML component library: buttons, forms, tables,
//! grid, navbars, overlays and feedback components rendered into
//! markup with a bundled CSS theme. Zero dependencies.

/// Collapsible sections.
pub mod accordion;
/// Small colored counters and labels.
pub mod badge;
/// Buttons, sizes and button groups.
pub mod button;
/// Content cards with headers and footers.
pub mod card;
/// Slide carousels.
pub mod carousel;
/// The theme color palette.
pub mod color;
/// The bundled stylesheet.
pub mod css;
/// Alerts and progress indicators.
pub mod feedback;
/// Inputs, selects, checks, switches and ranges.
pub mod forms;
/// Container, row and column layout.
pub mod grid;
/// Flexible list groups.
pub mod list_group;
/// Navbar and nav links.
pub mod navs;
/// Modal, offcanvas, dropdown and tooltip.
pub mod overlays;
/// The Render trait producing HTML.
pub mod render;
/// Styled tables.
pub mod table;

pub use accordion::Accordion;
pub use badge::Badge;
pub use button::{Button, ButtonGroup, ButtonSize};
pub use card::Card;
pub use carousel::Carousel;
pub use color::Color;
pub use feedback::{Alert, Placeholder, Progress, Spinner, Toast};
pub use forms::{Checkbox, Input, Radio, Range, Select, Switch};
pub use grid::{Container, Row};
pub use list_group::ListGroup;
pub use navs::{Breadcrumb, NavTabs, Navbar, Pagination};
pub use overlays::{Dropdown, Modal, Offcanvas, Tooltip};
pub use render::Render;
pub use table::Table;
