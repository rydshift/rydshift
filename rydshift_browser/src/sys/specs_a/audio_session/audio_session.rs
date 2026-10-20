// What `audio-session` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioSession`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioSession).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioSession`).
#[cfg_attr(rydshift, rydshift::host(interface = "AudioSession"))]
pub struct AudioSession {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for AudioSession {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AudioSession {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioSession {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioSession {}

impl Handle for AudioSession {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioSession {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AudioSession"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioSession {
    /// `AudioSession.type`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioSession.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> AudioSessionType {
        match self.absent {}
    }

    /// `AudioSession.type`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioSession.type`).
    #[cfg_attr(rydshift, rydshift::host(setter = "type"))]
    pub fn set_type_(&self, value: AudioSessionType) {
        let _ = value;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.audioSession`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Navigator.audioSession`).
    #[cfg_attr(rydshift, rydshift::host(getter = "audioSession"))]
    pub fn audio_session(&self, feature: crate::features::NavigatorAudioSession) -> AudioSession {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `AudioSessionType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioSessionType {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "playback"))]
    Playback,
    #[cfg_attr(rydshift, rydshift::host(value = "transient"))]
    Transient,
    #[cfg_attr(rydshift, rydshift::host(value = "transient-solo"))]
    TransientSolo,
    #[cfg_attr(rydshift, rydshift::host(value = "ambient"))]
    Ambient,
    #[cfg_attr(rydshift, rydshift::host(value = "play-and-record"))]
    PlayAndRecord,
}
