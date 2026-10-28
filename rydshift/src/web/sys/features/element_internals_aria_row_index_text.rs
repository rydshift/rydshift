// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ElementInternals.ariaRowIndexText`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaRowIndexText`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaRowIndexText {
    _detected: (),
}

impl ElementInternalsAriaRowIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ElementInternals.ariaRowIndexText")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomStateSet`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CustomStateSet {
    _detected: (),
}

impl CustomStateSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CustomStateSet"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VisibilityStateEntry`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VisibilityStateEntry {
    _detected: (),
}

impl VisibilityStateEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "VisibilityStateEntry"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ToggleEvent.source`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ToggleEvent.source`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ToggleEventSource {
    _detected: (),
}

impl ToggleEventSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ToggleEvent.source"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CommandEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CommandEvent {
    _detected: (),
}

impl CommandEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CommandEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CloseWatcher`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CloseWatcher {
    _detected: (),
}

impl CloseWatcher {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CloseWatcher"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DataTransferItem.webkitGetAsEntry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DataTransferItem.webkitGetAsEntry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DataTransferItemWebkitGetAsEntry {
    _detected: (),
}

impl DataTransferItemWebkitGetAsEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "DataTransferItem.webkitGetAsEntry")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DataTransferItem.getAsFileSystemHandle`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DataTransferItem.getAsFileSystemHandle`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DataTransferItemGetAsFileSystemHandle {
    _detected: (),
}

impl DataTransferItemGetAsFileSystemHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "DataTransferItem.getAsFileSystemHandle")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Origin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Origin {
    _detected: (),
}

impl Origin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Origin"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.navigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.navigation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowNavigation {
    _detected: (),
}

impl WindowNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Window.navigation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
