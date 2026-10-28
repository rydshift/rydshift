// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ContentVisibilityAutoStateChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ContentVisibilityAutoStateChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContentVisibilityAutoStateChangeEvent {
    _detected: (),
}

impl ContentVisibilityAutoStateChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "ContentVisibilityAutoStateChangeEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.featureSettings`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFace.featureSettings`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceFeatureSettings {
    _detected: (),
}

impl FontFaceFeatureSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FontFace.featureSettings")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.variationSettings`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.variationSettings`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceVariationSettings {
    _detected: (),
}

impl FontFaceVariationSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FontFace.variationSettings")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.ascentOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.ascentOverride`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceAscentOverride {
    _detected: (),
}

impl FontFaceAscentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FontFace.ascentOverride")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.descentOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.descentOverride`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceDescentOverride {
    _detected: (),
}

impl FontFaceDescentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FontFace.descentOverride")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.lineGapOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.lineGapOverride`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceLineGapOverride {
    _detected: (),
}

impl FontFaceLineGapOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FontFace.lineGapOverride")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSetLoadEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetLoadEvent {
    _detected: (),
}

impl FontFaceSetLoadEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "FontFaceSetLoadEvent"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.values`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.values`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetValues {
    _detected: (),
}

impl FontFaceSetValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "FontFaceSet.values"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.onloading`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.loading_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetOnloading {
    _detected: (),
}

impl FontFaceSetOnloading {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "FontFaceSet.onloading"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.onloadingdone`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingdone_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetOnloadingdone {
    _detected: (),
}

impl FontFaceSetOnloadingdone {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FontFaceSet.onloadingdone")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
