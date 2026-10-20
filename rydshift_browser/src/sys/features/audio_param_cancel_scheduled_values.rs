// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `AudioParam.cancelScheduledValues`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.cancelScheduledValues`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioParamCancelScheduledValues {
    _detected: (),
}

impl AudioParamCancelScheduledValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.cancelScheduledValues")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.cancelAndHoldAtTime`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.cancelAndHoldAtTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioParamCancelAndHoldAtTime {
    _detected: (),
}

impl AudioParamCancelAndHoldAtTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.cancelAndHoldAtTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.positionX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerPositionX {
    _detected: (),
}

impl AudioListenerPositionX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.positionX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.positionY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerPositionY {
    _detected: (),
}

impl AudioListenerPositionY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.positionY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.positionZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionZ`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerPositionZ {
    _detected: (),
}

impl AudioListenerPositionZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.positionZ"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.forwardX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerForwardX {
    _detected: (),
}

impl AudioListenerForwardX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.forwardX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.forwardY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerForwardY {
    _detected: (),
}

impl AudioListenerForwardY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.forwardY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.forwardZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardZ`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerForwardZ {
    _detected: (),
}

impl AudioListenerForwardZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.forwardZ"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerUpX {
    _detected: (),
}

impl AudioListenerUpX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.upX"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerUpY {
    _detected: (),
}

impl AudioListenerUpY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.upY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upZ`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerUpZ {
    _detected: (),
}

impl AudioListenerUpZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.upZ"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
