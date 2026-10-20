//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window, WorkerGlobalScope};

/// Proof that the scope has `XRDepthInformation.projectionMatrix`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.projectionMatrix`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrDepthInformationProjectionMatrix {
    _detected: (),
}

impl XrDepthInformationProjectionMatrix {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRDepthInformation.projectionMatrix")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRDepthInformation.transform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.transform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrDepthInformationTransform {
    _detected: (),
}

impl XrDepthInformationTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRDepthInformation.transform")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCPUDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrcpuDepthInformation {
    _detected: (),
}

impl XrcpuDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCPUDepthInformation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlDepthInformation {
    _detected: (),
}

impl XrWebGlDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRWebGLDepthInformation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SyncManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SyncManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SyncManager {
    _detected: (),
}

impl SyncManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SyncManager"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SyncEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SyncEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SyncEvent {
    _detected: (),
}

impl SyncEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SyncEvent"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DevicePosture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DevicePosture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DevicePosture {
    _detected: (),
}

impl DevicePosture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "DevicePosture"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIInputMap`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiInputMap {
    _detected: (),
}

impl MidiInputMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIInputMap"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIOutputMap`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiOutputMap {
    _detected: (),
}

impl MidiOutputMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIOutputMap"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIAccess`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIAccess`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiAccess {
    _detected: (),
}

impl MidiAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIAccess"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIPort`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiPort {
    _detected: (),
}

impl MidiPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIPort"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIInput`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiInput {
    _detected: (),
}

impl MidiInput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIInput"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIOutput`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiOutput {
    _detected: (),
}

impl MidiOutput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIOutput"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIOutput.clear`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MIDIOutput.clear`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiOutputClear {
    _detected: (),
}

impl MidiOutputClear {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MIDIOutput.clear"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIMessageEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIMessageEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiMessageEvent {
    _detected: (),
}

impl MidiMessageEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIMessageEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIConnectionEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MidiConnectionEvent {
    _detected: (),
}

impl MidiConnectionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIConnectionEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CrashReportContext`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CrashReportContext`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CrashReportContext {
    _detected: (),
}

impl CrashReportContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CrashReportContext"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
