// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLTemplateElement.shadowRootDelegatesFocus`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootDelegatesFocus`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootDelegatesFocus {
    _detected: (),
}

impl HtmlTemplateElementShadowRootDelegatesFocus {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLTemplateElement.shadowRootDelegatesFocus")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootSerializable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSerializable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootSerializable {
    _detected: (),
}

impl HtmlTemplateElementShadowRootSerializable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLTemplateElement.shadowRootSerializable")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootSlotAssignment`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSlotAssignment`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootSlotAssignment {
    _detected: (),
}

impl HtmlTemplateElementShadowRootSlotAssignment {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLTemplateElement.shadowRootSlotAssignment")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootClonable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootClonable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootClonable {
    _detected: (),
}

impl HtmlTemplateElementShadowRootClonable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLTemplateElement.shadowRootClonable")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootCustomElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootCustomElementRegistry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootCustomElementRegistry {
    _detected: (),
}

impl HtmlTemplateElementShadowRootCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLTemplateElement.shadowRootCustomElementRegistry")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.isContextLost`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.isContextLost`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DIsContextLost {
    _detected: (),
}

impl CanvasRenderingContext2DIsContextLost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.isContextLost")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.imageSmoothingQuality`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.imageSmoothingQuality`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DImageSmoothingQuality {
    _detected: (),
}

impl CanvasRenderingContext2DImageSmoothingQuality {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.imageSmoothingQuality")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.filter`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.filter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DFilter {
    _detected: (),
}

impl CanvasRenderingContext2DFilter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.filter")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.lang`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.lang`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DLang {
    _detected: (),
}

impl CanvasRenderingContext2DLang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.lang")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.font`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.font`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DFont {
    _detected: (),
}

impl CanvasRenderingContext2DFont {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.font")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
