// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.getContextAttributes`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.getContextAttributes`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DGetContextAttributes {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DGetContextAttributes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "OffscreenCanvasRenderingContext2D.getContextAttributes"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.isContextLost`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.isContextLost`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DIsContextLost {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DIsContextLost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.isContextLost")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.imageSmoothingQuality`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.imageSmoothingQuality`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DImageSmoothingQuality {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DImageSmoothingQuality {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "OffscreenCanvasRenderingContext2D.imageSmoothingQuality"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.filter`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.filter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DFilter {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFilter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.filter")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.lang`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.lang`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DLang {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DLang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.lang")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.font`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.font`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DFont {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFont {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.font")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.letterSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.letterSpacing`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DLetterSpacing {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DLetterSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.letterSpacing")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.fontKerning`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontKerning`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DFontKerning {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFontKerning {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.fontKerning")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.fontStretch`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontStretch`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DFontStretch {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFontStretch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.fontStretch")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
