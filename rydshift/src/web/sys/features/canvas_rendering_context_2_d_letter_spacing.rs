// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CanvasRenderingContext2D.letterSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.letterSpacing`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DLetterSpacing {
    _detected: (),
}

impl CanvasRenderingContext2DLetterSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.letterSpacing")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.fontKerning`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontKerning`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DFontKerning {
    _detected: (),
}

impl CanvasRenderingContext2DFontKerning {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.fontKerning")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.fontStretch`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontStretch`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DFontStretch {
    _detected: (),
}

impl CanvasRenderingContext2DFontStretch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.fontStretch")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.fontVariantCaps`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontVariantCaps`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DFontVariantCaps {
    _detected: (),
}

impl CanvasRenderingContext2DFontVariantCaps {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.fontVariantCaps")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.textRendering`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.textRendering`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DTextRendering {
    _detected: (),
}

impl CanvasRenderingContext2DTextRendering {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.textRendering")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.wordSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.wordSpacing`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasRenderingContext2DWordSpacing {
    _detected: (),
}

impl CanvasRenderingContext2DWordSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CanvasRenderingContext2D.wordSpacing")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextMetrics.emHeightAscent`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextMetrics.emHeightAscent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextMetricsEmHeightAscent {
    _detected: (),
}

impl TextMetricsEmHeightAscent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "TextMetrics.emHeightAscent")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextMetrics.emHeightDescent`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextMetrics.emHeightDescent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextMetricsEmHeightDescent {
    _detected: (),
}

impl TextMetricsEmHeightDescent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "TextMetrics.emHeightDescent")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvas.oncontextlost`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvas.contextlost_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasOncontextlost {
    _detected: (),
}

impl OffscreenCanvasOncontextlost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvas.oncontextlost")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvas.oncontextrestored`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvas.contextrestored_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasOncontextrestored {
    _detected: (),
}

impl OffscreenCanvasOncontextrestored {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvas.oncontextrestored")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
