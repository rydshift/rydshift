// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Touch.screenX`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.screenX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchScreenX {
    _detected: (),
}

impl TouchScreenX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.screenX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.screenY`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.screenY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchScreenY {
    _detected: (),
}

impl TouchScreenY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.screenY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.clientX`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.clientX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchClientX {
    _detected: (),
}

impl TouchClientX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.clientX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.clientY`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.clientY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchClientY {
    _detected: (),
}

impl TouchClientY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.clientY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.pageX`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.pageX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchPageX {
    _detected: (),
}

impl TouchPageX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.pageX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.pageY`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.pageY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchPageY {
    _detected: (),
}

impl TouchPageY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.pageY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.radiusX`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.radiusX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchRadiusX {
    _detected: (),
}

impl TouchRadiusX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.radiusX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.radiusY`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.radiusY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchRadiusY {
    _detected: (),
}

impl TouchRadiusY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.radiusY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.rotationAngle`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.rotationAngle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchRotationAngle {
    _detected: (),
}

impl TouchRotationAngle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.rotationAngle"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch.force`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.force`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TouchForce {
    _detected: (),
}

impl TouchForce {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Touch.force"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
