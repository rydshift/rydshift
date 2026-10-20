// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GamepadHapticActuator`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuator {
    _detected: (),
}

impl GamepadHapticActuator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GamepadHapticActuator"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.effects`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.effects`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorEffects {
    _detected: (),
}

impl GamepadHapticActuatorEffects {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.effects")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.playEffect`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorPlayEffect {
    _detected: (),
}

impl GamepadHapticActuatorPlayEffect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.playEffect")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.reset`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.reset`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorReset {
    _detected: (),
}

impl GamepadHapticActuatorReset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.reset")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.pulse`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadHapticActuator.pulse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorPulse {
    _detected: (),
}

impl GamepadHapticActuatorPulse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.pulse")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPositionTryRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPositionTryRule {
    _detected: (),
}

impl CssPositionTryRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPositionTryRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPositionTryDescriptors`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPositionTryDescriptors {
    _detected: (),
}

impl CssPositionTryDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPositionTryDescriptors"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPositionTryDescriptors.position-area`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.position-area`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPositionTryDescriptorsPositionArea {
    _detected: (),
}

impl CssPositionTryDescriptorsPositionArea {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSPositionTryDescriptors.position-area")
    )]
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

/// Proof that the scope has `MediaStreamTrack.muted`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.muted`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackMuted {
    _detected: (),
}

impl MediaStreamTrackMuted {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaStreamTrack.muted"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
