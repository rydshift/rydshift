// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `TrustedScript`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScript`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TrustedScript {
    _detected: (),
}

impl TrustedScript {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TrustedScript"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScript.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScript.toJSON`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TrustedScriptToJson {
    _detected: (),
}

impl TrustedScriptToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "TrustedScript.toJSON"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScriptURL`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScriptURL`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TrustedScriptUrl {
    _detected: (),
}

impl TrustedScriptUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TrustedScriptURL"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScriptURL.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScriptURL.toJSON`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TrustedScriptUrlToJson {
    _detected: (),
}

impl TrustedScriptUrlToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "TrustedScriptURL.toJSON")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedTypePolicyFactory`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TrustedTypePolicyFactory {
    _detected: (),
}

impl TrustedTypePolicyFactory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "TrustedTypePolicyFactory")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedTypePolicy`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TrustedTypePolicy {
    _detected: (),
}

impl TrustedTypePolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TrustedTypePolicy"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaData {
    _detected: (),
}

impl NavigatorUaData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "NavigatorUAData"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData.platform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.platform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaDataPlatform {
    _detected: (),
}

impl NavigatorUaDataPlatform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "NavigatorUAData.platform")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData.toJSON`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.toJSON`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaDataToJson {
    _detected: (),
}

impl NavigatorUaDataToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "NavigatorUAData.toJSON"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `UIEvent.sourceCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.UIEvent.sourceCapabilities`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventSourceCapabilities {
    _detected: (),
}

impl UiEventSourceCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "UIEvent.sourceCapabilities")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `UIEvent.which`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.which`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventWhich {
    _detected: (),
}

impl UiEventWhich {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "UIEvent.which"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
