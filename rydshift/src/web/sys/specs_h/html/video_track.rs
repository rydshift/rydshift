// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `VideoTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoTrack).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoTrack"))]
pub struct VideoTrack {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for VideoTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoTrack {}

impl Handle for VideoTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoTrack"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoTrack {
    /// `VideoTrack.id`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `VideoTrack.kind`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.kind`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kind"))]
    pub fn kind(&self) -> String {
        match self.absent {}
    }

    /// `VideoTrack.label`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `VideoTrack.language`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.language`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "language"))]
    pub fn language(&self) -> String {
        match self.absent {}
    }

    /// `VideoTrack.selected`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.selected`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selected"))]
    pub fn selected(&self) -> bool {
        match self.absent {}
    }

    /// `VideoTrack.selected`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.selected`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selected"))]
    pub fn set_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `TextTrackList`: [MDN](https://developer.mozilla.org/docs/Web/API/TextTrackList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextTrackList"))]
pub struct TextTrackList {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for TextTrackList {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for TextTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextTrackList {}

impl Handle for TextTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextTrackList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextTrackList {
    /// `TextTrackList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `TextTrackList.getTrackById`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTrackById"))]
    pub fn get_track_by_id(&self, id: &str) -> Option<TextTrack> {
        let _ = id;
        match self.absent {}
    }

    /// `TextTrackList.onchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `TextTrackList.onchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackList.onaddtrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaddtrack"))]
    pub fn onaddtrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `TextTrackList.onaddtrack`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaddtrack"))]
    pub fn set_onaddtrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackList.onremovetrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onremovetrack"))]
    pub fn onremovetrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `TextTrackList.onremovetrack`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onremovetrack"))]
    pub fn set_onremovetrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
