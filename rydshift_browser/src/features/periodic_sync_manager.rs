//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{
    Global, IntersectionObserver, IntersectionObserverEntry, Window, WorkerGlobalScope,
};

/// Proof that the scope has `PeriodicSyncManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PeriodicSyncManager {
    _detected: (),
}

impl PeriodicSyncManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PeriodicSyncManager"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PeriodicSyncEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PeriodicSyncEvent {
    _detected: (),
}

impl PeriodicSyncEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PeriodicSyncEvent"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Keyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Keyboard {
    _detected: (),
}

impl Keyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Keyboard"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Keyboard.getLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.getLayoutMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct KeyboardGetLayoutMap {
    _detected: (),
}

impl KeyboardGetLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Keyboard.getLayoutMap"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.scrollMargin`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IntersectionObserver.scrollMargin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IntersectionObserverScrollMargin {
    _detected: (),
}

impl IntersectionObserverScrollMargin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IntersectionObserver.scrollMargin")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.delay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.delay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IntersectionObserverDelay {
    _detected: (),
}

impl IntersectionObserverDelay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "IntersectionObserver.delay"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.trackVisibility`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.trackVisibility`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IntersectionObserverTrackVisibility {
    _detected: (),
}

impl IntersectionObserverTrackVisibility {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IntersectionObserver.trackVisibility")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserverEntry.isVisible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserverEntry.isVisible`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IntersectionObserverEntryIsVisible {
    _detected: (),
}

impl IntersectionObserverEntryIsVisible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IntersectionObserverEntry.isVisible")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USB`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USB`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Usb {
    _detected: (),
}

impl Usb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USB"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBConnectionEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBConnectionEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbConnectionEvent {
    _detected: (),
}

impl UsbConnectionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBConnectionEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBInTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbInTransferResult {
    _detected: (),
}

impl UsbInTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBInTransferResult"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBOutTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbOutTransferResult {
    _detected: (),
}

impl UsbOutTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBOutTransferResult"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousInTransferPacket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferPacket`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbIsochronousInTransferPacket {
    _detected: (),
}

impl UsbIsochronousInTransferPacket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "USBIsochronousInTransferPacket")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousInTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbIsochronousInTransferResult {
    _detected: (),
}

impl UsbIsochronousInTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "USBIsochronousInTransferResult")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousOutTransferPacket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbIsochronousOutTransferPacket {
    _detected: (),
}

impl UsbIsochronousOutTransferPacket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "USBIsochronousOutTransferPacket")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousOutTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbIsochronousOutTransferResult {
    _detected: (),
}

impl UsbIsochronousOutTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "USBIsochronousOutTransferResult")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBDevice`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbDevice {
    _detected: (),
}

impl UsbDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBDevice"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
