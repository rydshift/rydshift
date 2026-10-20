// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `VisualViewport`: [MDN](https://developer.mozilla.org/docs/Web/API/VisualViewport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "VisualViewport"))]
pub struct VisualViewport {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for VisualViewport {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VisualViewport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VisualViewport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VisualViewport {}

impl Handle for VisualViewport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VisualViewport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VisualViewport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VisualViewport {
    /// `VisualViewport.offsetLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetLeft"))]
    pub fn offset_left(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.offsetTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetTop"))]
    pub fn offset_top(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.pageLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pageLeft"))]
    pub fn page_left(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.pageTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pageTop"))]
    pub fn page_top(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.onresize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onresize"))]
    pub fn onresize(&self) -> JsValue {
        match self.absent {}
    }

    /// `VisualViewport.onresize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onresize"))]
    pub fn set_onresize(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `VisualViewport.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }
}

impl VisualViewport {
    /// `VisualViewport.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `VisualViewport.onscrollend`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.VisualViewport.scrollend_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onscrollend"))]
    pub fn onscrollend(&self, feature: crate::features::VisualViewportOnscrollend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `VisualViewport.onscrollend`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.VisualViewport.scrollend_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::features::VisualViewportOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `CaretPositionFromPointOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CaretPositionFromPointOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "shadowRoots"))]
    pub shadow_roots: Option<Vec<ShadowRoot>>,
}

/// The dictionary `CheckVisibilityOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CheckVisibilityOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "checkOpacity"))]
    pub check_opacity: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "checkVisibilityCSS"))]
    pub check_visibility_css: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "contentVisibilityAuto"))]
    pub content_visibility_auto: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "opacityProperty"))]
    pub opacity_property: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "visibilityProperty"))]
    pub visibility_property: Option<bool>,
}

/// The dictionary `ScrollIntoViewOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ScrollIntoViewOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "behavior"))]
    pub behavior: Option<ScrollBehavior>,
    #[cfg_attr(rydshift, rydshift::host(member = "block"))]
    pub block: Option<ScrollLogicalPosition>,
    #[cfg_attr(rydshift, rydshift::host(member = "inline"))]
    pub inline: Option<ScrollLogicalPosition>,
    #[cfg_attr(rydshift, rydshift::host(member = "container"))]
    pub container: Option<ScrollIntoViewContainer>,
}

/// The dictionary `ScrollToOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ScrollToOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "behavior"))]
    pub behavior: Option<ScrollBehavior>,
    #[cfg_attr(rydshift, rydshift::host(member = "left"))]
    pub left: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "top"))]
    pub top: Option<f64>,
}
