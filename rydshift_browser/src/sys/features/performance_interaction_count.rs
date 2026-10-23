// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Performance.interactionCount`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.interactionCount`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceInteractionCount {
    _detected: (),
}

impl PerformanceInteractionCount {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Performance.interactionCount")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigation {
    _detected: (),
}

impl PerformanceNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceNavigation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Performance.measureUserAgentSpecificMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Performance.measureUserAgentSpecificMemory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceMeasureUserAgentSpecificMemory {
    _detected: (),
}

impl PerformanceMeasureUserAgentSpecificMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Performance.measureUserAgentSpecificMemory")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAllCollection`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAllCollection {
    _detected: (),
}

impl HtmlAllCollection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLAllCollection"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAllCollection.length`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection.length`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAllCollectionLength {
    _detected: (),
}

impl HtmlAllCollectionLength {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLAllCollection.length"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.accessKeyLabel`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.accessKeyLabel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementAccessKeyLabel {
    _detected: (),
}

impl HtmlElementAccessKeyLabel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.accessKeyLabel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.writingSuggestions`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLElement.writingSuggestions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementWritingSuggestions {
    _detected: (),
}

impl HtmlElementWritingSuggestions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLElement.writingSuggestions")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.autocapitalize`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocapitalize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementAutocapitalize {
    _detected: (),
}

impl HtmlElementAutocapitalize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.autocapitalize"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.autocorrect`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocorrect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementAutocorrect {
    _detected: (),
}

impl HtmlElementAutocorrect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.autocorrect"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.showPopover`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.showPopover`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementShowPopover {
    _detected: (),
}

impl HtmlElementShowPopover {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.showPopover"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
