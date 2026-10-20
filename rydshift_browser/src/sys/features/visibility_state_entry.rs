// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `VisibilityStateEntry`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VisibilityStateEntry {
    _detected: (),
}

impl VisibilityStateEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VisibilityStateEntry"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ToggleEvent.source`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ToggleEvent.source`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ToggleEventSource {
    _detected: (),
}

impl ToggleEventSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ToggleEvent.source"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CommandEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CommandEvent {
    _detected: (),
}

impl CommandEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CommandEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CloseWatcher`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CloseWatcher {
    _detected: (),
}

impl CloseWatcher {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CloseWatcher"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DataTransferItem.getAsFileSystemHandle`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DataTransferItem.getAsFileSystemHandle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DataTransferItemGetAsFileSystemHandle {
    _detected: (),
}

impl DataTransferItemGetAsFileSystemHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DataTransferItem.getAsFileSystemHandle")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DataTransferItem.webkitGetAsEntry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DataTransferItem.webkitGetAsEntry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DataTransferItemWebkitGetAsEntry {
    _detected: (),
}

impl DataTransferItemWebkitGetAsEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DataTransferItem.webkitGetAsEntry")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Origin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Origin {
    _detected: (),
}

impl Origin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Origin"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.navigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.navigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowNavigation {
    _detected: (),
}

impl WindowNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.navigation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.open`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.open`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOpen {
    _detected: (),
}

impl WindowOpen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.open"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.originAgentCluster`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.originAgentCluster`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOriginAgentCluster {
    _detected: (),
}

impl WindowOriginAgentCluster {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.originAgentCluster"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.ondeviceorientationabsolute`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.deviceorientationabsolute_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOndeviceorientationabsolute {
    _detected: (),
}

impl WindowOndeviceorientationabsolute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.ondeviceorientationabsolute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
