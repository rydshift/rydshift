// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `DataCue`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DataCue {
    _detected: (),
}

impl DataCue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "DataCue"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DevicePosture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DevicePosture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DevicePosture {
    _detected: (),
}

impl DevicePosture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "DevicePosture"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DigitalCredential`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DigitalCredential {
    _detected: (),
}

impl DigitalCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "DigitalCredential"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentPictureInPicture`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPictureInPicture {
    _detected: (),
}

impl DocumentPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "DocumentPictureInPicture")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentPictureInPictureEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPictureInPictureEvent {
    _detected: (),
}

impl DocumentPictureInPictureEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "DocumentPictureInPictureEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.srcElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.srcElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventSrcElement {
    _detected: (),
}

impl EventSrcElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Event.srcElement"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.cancelBubble`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventCancelBubble {
    _detected: (),
}

impl EventCancelBubble {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Event.cancelBubble"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.returnValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventReturnValue {
    _detected: (),
}

impl EventReturnValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Event.returnValue"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.initEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventInitEvent {
    _detected: (),
}

impl EventInitEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Event.initEvent"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EventTarget.when`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EventTarget.when`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventTargetWhen {
    _detected: (),
}

impl EventTargetWhen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "EventTarget.when"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AbortSignal.timeout`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AbortSignal.timeout_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbortSignalTimeout {
    _detected: (),
}

impl AbortSignalTimeout {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "AbortSignal.timeout"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
