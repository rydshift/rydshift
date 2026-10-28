// What `model-element` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLModelElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLModelElement).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLModelElement"))]
pub struct HtmlModelElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlModelElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlModelElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlModelElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlModelElement {}

impl Handle for HtmlModelElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlModelElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLModelElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlModelElement {
    /// `HTMLModelElement.ready`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.ready`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ready", throws, promise))]
    pub fn ready(&self) -> Promised<Result<HtmlModelElement, JsError>> {
        match self.absent {}
    }

    /// `HTMLModelElement.boundingBoxCenter`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.boundingBoxCenter`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "boundingBoxCenter"))]
    pub fn bounding_box_center(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `HTMLModelElement.boundingBoxExtents`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.boundingBoxExtents`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "boundingBoxExtents"))]
    pub fn bounding_box_extents(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `HTMLModelElement.entityTransform`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.entityTransform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "entityTransform"))]
    pub fn entity_transform(&self) -> DomMatrixReadOnly {
        match self.absent {}
    }

    /// `HTMLModelElement.entityTransform`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.entityTransform`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "entityTransform"))]
    pub fn set_entity_transform(&self, value: &DomMatrixReadOnly) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLModelElement.environmentMap`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.environmentMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "environmentMap"))]
    pub fn environment_map(&self) -> String {
        match self.absent {}
    }

    /// `HTMLModelElement.environmentMap`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.environmentMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "environmentMap"))]
    pub fn set_environment_map(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLModelElement.environmentMapReady`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.environmentMapReady`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "environmentMapReady", throws, promise)
    )]
    pub fn environment_map_ready(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `HTMLModelElement.stageMode`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.stageMode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stageMode"))]
    pub fn stage_mode(&self) -> String {
        match self.absent {}
    }

    /// `HTMLModelElement.stageMode`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement.stageMode`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "stageMode"))]
    pub fn set_stage_mode(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
