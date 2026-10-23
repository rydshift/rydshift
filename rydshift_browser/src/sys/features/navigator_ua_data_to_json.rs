// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `NavigatorUAData.toJSON`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaDataToJson {
    _detected: (),
}

impl NavigatorUaDataToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigatorUAData.toJSON"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `UIEvent.sourceCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.UIEvent.sourceCapabilities`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventSourceCapabilities {
    _detected: (),
}

impl UiEventSourceCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "UIEvent.sourceCapabilities"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `UIEvent.which`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.which`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventWhich {
    _detected: (),
}

impl UiEventWhich {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "UIEvent.which"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputEvent.isComposing`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.InputEvent.isComposing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputEventIsComposing {
    _detected: (),
}

impl InputEventIsComposing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "InputEvent.isComposing"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardEvent.code`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.code`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardEventCode {
    _detected: (),
}

impl KeyboardEventCode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "KeyboardEvent.code"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardEvent.repeat`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.repeat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardEventRepeat {
    _detected: (),
}

impl KeyboardEventRepeat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "KeyboardEvent.repeat"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardEvent.isComposing`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.KeyboardEvent.isComposing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardEventIsComposing {
    _detected: (),
}

impl KeyboardEventIsComposing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "KeyboardEvent.isComposing"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardEvent.initKeyboardEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardEventInitKeyboardEvent {
    _detected: (),
}

impl KeyboardEventInitKeyboardEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "KeyboardEvent.initKeyboardEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextEvent {
    _detected: (),
}

impl TextEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TextEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `URL.parse`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URL.parse_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlParse {
    _detected: (),
}

impl UrlParse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "URL.parse"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `URLPattern`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlPattern {
    _detected: (),
}

impl UrlPattern {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "URLPattern"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
