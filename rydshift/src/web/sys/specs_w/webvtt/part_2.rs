// What `webvtt` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VttRegion {
    /// `new VTTRegion(..)`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.VTTRegion`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VTTRegion", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::VttRegion,
    ) -> Result<VttRegion, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `VTTRegion.id`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `VTTRegion.id`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "id"))]
    pub fn set_id(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTRegion.width`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `VTTRegion.width`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTRegion.lines`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.lines`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lines"))]
    pub fn lines(&self, feature: crate::web::sys::features::VttRegionLines) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `VTTRegion.lines`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.lines`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lines"))]
    pub fn set_lines(&self, feature: crate::web::sys::features::VttRegionLines, value: u32) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VTTRegion.regionAnchorX`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.regionAnchorX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "regionAnchorX"))]
    pub fn region_anchor_x(&self) -> f64 {
        match self.absent {}
    }

    /// `VTTRegion.regionAnchorX`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.regionAnchorX`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "regionAnchorX"))]
    pub fn set_region_anchor_x(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTRegion.regionAnchorY`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.regionAnchorY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "regionAnchorY"))]
    pub fn region_anchor_y(&self) -> f64 {
        match self.absent {}
    }
}

impl VttRegion {
    /// `VTTRegion.regionAnchorY`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.regionAnchorY`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "regionAnchorY"))]
    pub fn set_region_anchor_y(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTRegion.viewportAnchorX`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.viewportAnchorX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewportAnchorX"))]
    pub fn viewport_anchor_x(&self) -> f64 {
        match self.absent {}
    }

    /// `VTTRegion.viewportAnchorX`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.viewportAnchorX`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "viewportAnchorX"))]
    pub fn set_viewport_anchor_x(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTRegion.viewportAnchorY`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.viewportAnchorY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewportAnchorY"))]
    pub fn viewport_anchor_y(&self) -> f64 {
        match self.absent {}
    }

    /// `VTTRegion.viewportAnchorY`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.viewportAnchorY`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "viewportAnchorY"))]
    pub fn set_viewport_anchor_y(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTRegion.scroll`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.scroll`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scroll"))]
    pub fn scroll(&self) -> ScrollSetting {
        match self.absent {}
    }

    /// `VTTRegion.scroll`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.scroll`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scroll"))]
    pub fn set_scroll(&self, value: ScrollSetting) {
        let _ = value;
        match self.absent {}
    }
}

/// The enumeration `DirectionSetting`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DirectionSetting {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rl"))]
    Rl,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "lr"))]
    Lr,
}

/// The enumeration `AutoKeyword`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AutoKeyword {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
}

/// The enumeration `LineAlignSetting`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LineAlignSetting {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "end"))]
    End,
}
