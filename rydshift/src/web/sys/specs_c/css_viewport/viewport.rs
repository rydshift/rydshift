// What `css-viewport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Viewport`: [MDN](https://developer.mozilla.org/docs/Web/API/Viewport).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Viewport`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Viewport"))]
pub struct Viewport {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Viewport {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Viewport {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Viewport {}

impl Handle for Viewport {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Viewport {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Viewport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Viewport {
    /// `Viewport.segments`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Viewport.segments`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "segments"))]
    pub fn segments(&self) -> Option<Vec<DomRect>> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.viewport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.viewport`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewport"))]
    pub fn viewport(&self, feature: crate::web::sys::features::WindowViewport) -> Viewport {
        let _ = feature;
        match self.absent {}
    }
}
