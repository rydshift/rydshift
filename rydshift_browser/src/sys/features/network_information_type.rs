// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `NetworkInformation.type`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.type`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetworkInformationType {
    _detected: (),
}

impl NetworkInformationType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NetworkInformation.type"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation.downlinkMax`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlinkMax`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetworkInformationDownlinkMax {
    _detected: (),
}

impl NetworkInformationDownlinkMax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NetworkInformation.downlinkMax")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation.saveData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.saveData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetworkInformationSaveData {
    _detected: (),
}

impl NetworkInformationSaveData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NetworkInformation.saveData")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardLayoutMap {
    _detected: (),
}

impl KeyboardLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "KeyboardLayoutMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EyeDropper`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EyeDropper`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EyeDropper {
    _detected: (),
}

impl EyeDropper {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EyeDropper"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputDeviceCapabilities {
    _detected: (),
}

impl InputDeviceCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "InputDeviceCapabilities"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LanguageModel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LanguageModel {
    _detected: (),
}

impl LanguageModel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LanguageModel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.srcElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.srcElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventSrcElement {
    _detected: (),
}

impl EventSrcElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.srcElement"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.cancelBubble`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventCancelBubble {
    _detected: (),
}

impl EventCancelBubble {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.cancelBubble"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.returnValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventReturnValue {
    _detected: (),
}

impl EventReturnValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.returnValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.initEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventInitEvent {
    _detected: (),
}

impl EventInitEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.initEvent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
