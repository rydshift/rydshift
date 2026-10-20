//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Navigator, Window};

/// Proof that the scope has `NotRestoredReasonDetails`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasonDetails`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NotRestoredReasonDetails {
    _detected: (),
}

impl NotRestoredReasonDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NotRestoredReasonDetails"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotRestoredReasons`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NotRestoredReasons {
    _detected: (),
}

impl NotRestoredReasons {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NotRestoredReasons"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Sanitizer {
    _detected: (),
}

impl Sanitizer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Sanitizer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer.allowProcessingInstruction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.allowProcessingInstruction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SanitizerAllowProcessingInstruction {
    _detected: (),
}

impl SanitizerAllowProcessingInstruction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Sanitizer.allowProcessingInstruction")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer.removeProcessingInstruction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.removeProcessingInstruction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SanitizerRemoveProcessingInstruction {
    _detected: (),
}

impl SanitizerRemoveProcessingInstruction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Sanitizer.removeProcessingInstruction")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.scheduling`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.scheduling`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorScheduling {
    _detected: (),
}

impl NavigatorScheduling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.scheduling"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.presentation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.presentation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorPresentation {
    _detected: (),
}

impl NavigatorPresentation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.presentation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getInstalledRelatedApps`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getInstalledRelatedApps`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorGetInstalledRelatedApps {
    _detected: (),
}

impl NavigatorGetInstalledRelatedApps {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.getInstalledRelatedApps")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.keyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.keyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorKeyboard {
    _detected: (),
}

impl NavigatorKeyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.keyboard"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.usb`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.usb`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorUsb {
    _detected: (),
}

impl NavigatorUsb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.usb"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.audioSession`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.Navigator.audioSession`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorAudioSession {
    _detected: (),
}

impl NavigatorAudioSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.audioSession"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.serial`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.serial`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorSerial {
    _detected: (),
}

impl NavigatorSerial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.serial"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.contacts`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.contacts`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorContacts {
    _detected: (),
}

impl NavigatorContacts {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.contacts"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.devicePosture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.devicePosture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorDevicePosture {
    _detected: (),
}

impl NavigatorDevicePosture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.devicePosture"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.requestMIDIAccess`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.requestMIDIAccess`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorRequestMidiAccess {
    _detected: (),
}

impl NavigatorRequestMidiAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.requestMIDIAccess")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.bluetooth`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.bluetooth`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorBluetooth {
    _detected: (),
}

impl NavigatorBluetooth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.bluetooth"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.deprecatedReplaceInURN`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deprecatedReplaceInURN`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorDeprecatedReplaceInUrn {
    _detected: (),
}

impl NavigatorDeprecatedReplaceInUrn {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.deprecatedReplaceInURN")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
