// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `FontFace.lineGapOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.lineGapOverride`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceLineGapOverride {
    _detected: (),
}

impl FontFaceLineGapOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.lineGapOverride"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSetLoadEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetLoadEvent {
    _detected: (),
}

impl FontFaceSetLoadEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FontFaceSetLoadEvent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.values`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.values`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetValues {
    _detected: (),
}

impl FontFaceSetValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFaceSet.values"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.onloading`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.loading_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetOnloading {
    _detected: (),
}

impl FontFaceSetOnloading {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFaceSet.onloading"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.onloadingdone`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingdone_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetOnloadingdone {
    _detected: (),
}

impl FontFaceSetOnloadingdone {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFaceSet.onloadingdone"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSet.onloadingerror`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingerror_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetOnloadingerror {
    _detected: (),
}

impl FontFaceSetOnloadingerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFaceSet.onloadingerror"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShift {
    _detected: (),
}

impl LayoutShift {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LayoutShift"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift.sources`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.sources`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShiftSources {
    _detected: (),
}

impl LayoutShiftSources {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "LayoutShift.sources"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShiftAttribution`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShiftAttribution {
    _detected: (),
}

impl LayoutShiftAttribution {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LayoutShiftAttribution"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.region`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.region`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttCueRegion {
    _detected: (),
}

impl VttCueRegion {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VTTCue.region"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.lineAlign`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.lineAlign`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttCueLineAlign {
    _detected: (),
}

impl VttCueLineAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VTTCue.lineAlign"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
