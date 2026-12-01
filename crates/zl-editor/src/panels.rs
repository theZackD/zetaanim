pub mod inspector;
pub mod scene;
pub mod timeline;
pub mod viewport;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Panel {
    Scene,
    Viewport,
    Inspector,
    Timeline,
}

impl Panel {
    pub fn title(self) -> &'static str {
        match self {
            Panel::Scene => "Scène",
            Panel::Viewport => "Aperçu",
            Panel::Inspector => "Inspecteur",
            Panel::Timeline => "Timeline",
        }
    }
}
