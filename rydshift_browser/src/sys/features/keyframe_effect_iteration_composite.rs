// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `KeyframeEffect.iterationComposite`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.KeyframeEffect.iterationComposite`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeEffectIterationComposite {
    _detected: (),
}

impl KeyframeEffectIterationComposite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "KeyframeEffect.iterationComposite")
    )]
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

/// Proof that the scope has `InputEvent.isComposing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.InputEvent.isComposing`).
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
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.isComposing`).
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

/// Proof that the scope has `WEBGL_draw_buffers`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_draw_buffers`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglDrawBuffers {
    _detected: (),
}

impl WebglDrawBuffers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WEBGL_draw_buffers"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
