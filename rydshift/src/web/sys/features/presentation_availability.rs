// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PresentationAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationAvailability {
    _detected: (),
}

impl PresentationAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PresentationAvailability")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionAvailableEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionAvailableEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionAvailableEvent {
    _detected: (),
}

impl PresentationConnectionAvailableEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PresentationConnectionAvailableEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnection {
    _detected: (),
}

impl PresentationConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PresentationConnection"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.url`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.url`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionUrl {
    _detected: (),
}

impl PresentationConnectionUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PresentationConnection.url")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.close`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionClose {
    _detected: (),
}

impl PresentationConnectionClose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PresentationConnection.close")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.terminate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionTerminate {
    _detected: (),
}

impl PresentationConnectionTerminate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PresentationConnection.terminate")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.onconnect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.connect_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionOnconnect {
    _detected: (),
}

impl PresentationConnectionOnconnect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PresentationConnection.onconnect")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.onclose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionOnclose {
    _detected: (),
}

impl PresentationConnectionOnclose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PresentationConnection.onclose")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.onterminate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionOnterminate {
    _detected: (),
}

impl PresentationConnectionOnterminate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PresentationConnection.onterminate")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionCloseEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionCloseEvent {
    _detected: (),
}

impl PresentationConnectionCloseEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PresentationConnectionCloseEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionList`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionList {
    _detected: (),
}

impl PresentationConnectionList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PresentationConnectionList")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
