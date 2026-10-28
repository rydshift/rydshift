// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioTrack {
    /// `AudioTrack.id`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `AudioTrack.kind`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.kind`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kind"))]
    pub fn kind(&self) -> String {
        match self.absent {}
    }

    /// `AudioTrack.label`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `AudioTrack.language`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.language`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "language"))]
    pub fn language(&self) -> String {
        match self.absent {}
    }

    /// `AudioTrack.enabled`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.enabled`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "enabled"))]
    pub fn enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AudioTrack.enabled`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.enabled`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "enabled"))]
    pub fn set_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `VideoTrackList`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoTrackList).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoTrackList"))]
pub struct VideoTrackList {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for VideoTrackList {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VideoTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoTrackList {}

impl Handle for VideoTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoTrackList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoTrackList {
    /// `VideoTrackList.length`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoTrackList.getTrackById`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.getTrackById`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTrackById"))]
    pub fn get_track_by_id(&self, id: &str) -> Option<VideoTrack> {
        let _ = id;
        match self.absent {}
    }

    /// `VideoTrackList.selectedIndex`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.selectedIndex`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectedIndex"))]
    pub fn selected_index(&self) -> i32 {
        match self.absent {}
    }

    /// `VideoTrackList.onchange`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `VideoTrackList.onchange`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `VideoTrackList.onaddtrack`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.addtrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaddtrack"))]
    pub fn onaddtrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `VideoTrackList.onaddtrack`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.addtrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaddtrack"))]
    pub fn set_onaddtrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `VideoTrackList.onremovetrack`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.removetrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onremovetrack"))]
    pub fn onremovetrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `VideoTrackList.onremovetrack`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList.removetrack_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onremovetrack"))]
    pub fn set_onremovetrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
