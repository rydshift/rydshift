// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaError {
    /// `MediaError.code`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "code"))]
    pub fn code(&self) -> u16 {
        match self.absent {}
    }

    /// `MediaError.message`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}

impl MediaError {
    /// `MediaError.MEDIA_ERR_ABORTED`.
    pub const MEDIA_ERR_ABORTED: u16 = 1;

    /// `MediaError.MEDIA_ERR_NETWORK`.
    pub const MEDIA_ERR_NETWORK: u16 = 2;

    /// `MediaError.MEDIA_ERR_DECODE`.
    pub const MEDIA_ERR_DECODE: u16 = 3;

    /// `MediaError.MEDIA_ERR_SRC_NOT_SUPPORTED`.
    pub const MEDIA_ERR_SRC_NOT_SUPPORTED: u16 = 4;
}

/// `AudioTrackList`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioTrackList).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioTrackList"))]
pub struct AudioTrackList {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for AudioTrackList {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AudioTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioTrackList {}

impl Handle for AudioTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioTrackList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioTrackList {
    /// `AudioTrackList.length`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioTrackList.getTrackById`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.getTrackById`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTrackById"))]
    pub fn get_track_by_id(&self, id: &str) -> JsValue {
        let _ = id;
        match self.absent {}
    }

    /// `AudioTrackList.onchange`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `AudioTrackList.onchange`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioTrackList.onaddtrack`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.addtrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaddtrack"))]
    pub fn onaddtrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `AudioTrackList.onaddtrack`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.addtrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaddtrack"))]
    pub fn set_onaddtrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioTrackList.onremovetrack`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.removetrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onremovetrack"))]
    pub fn onremovetrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `AudioTrackList.onremovetrack`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList.removetrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onremovetrack"))]
    pub fn set_onremovetrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `AudioTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioTrack).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioTrack"))]
pub struct AudioTrack {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AudioTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioTrack {}

impl Handle for AudioTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioTrack"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
