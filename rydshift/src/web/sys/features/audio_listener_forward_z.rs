// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `AudioListener.forwardZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardZ`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerForwardZ {
    _detected: (),
}

impl AudioListenerForwardZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioListener.forwardZ"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upX`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerUpX {
    _detected: (),
}

impl AudioListenerUpX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioListener.upX"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upY`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerUpY {
    _detected: (),
}

impl AudioListenerUpY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioListener.upY"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upZ`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioListenerUpZ {
    _detected: (),
}

impl AudioListenerUpZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioListener.upZ"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioProcessingEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioProcessingEvent {
    _detected: (),
}

impl AudioProcessingEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AudioProcessingEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackAudioSourceNode`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaStreamTrackAudioSourceNode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackAudioSourceNode {
    _detected: (),
}

impl MediaStreamTrackAudioSourceNode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "MediaStreamTrackAudioSourceNode")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScriptProcessorNode`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScriptProcessorNode {
    _detected: (),
}

impl ScriptProcessorNode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ScriptProcessorNode"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioWorklet.port`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioWorklet.port`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioWorkletPort {
    _detected: (),
}

impl AudioWorkletPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioWorklet.port"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioPlaybackStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioPlaybackStats {
    _detected: (),
}

impl AudioPlaybackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AudioPlaybackStats"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.toJSON`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialToJson {
    _detected: (),
}

impl PublicKeyCredentialToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PublicKeyCredential.toJSON")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.getClientCapabilities`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.getClientCapabilities_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialGetClientCapabilities {
    _detected: (),
}

impl PublicKeyCredentialGetClientCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_static = "PublicKeyCredential.getClientCapabilities")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
