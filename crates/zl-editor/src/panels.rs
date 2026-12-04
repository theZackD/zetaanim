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
