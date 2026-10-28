// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.volume`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.volume`).
    #[cfg_attr(rydshift, rydshift::web(setter = "volume", throws))]
    pub fn set_volume(
        &self,
        feature: crate::features::HtmlMediaElementVolume,
        value: f64,
    ) -> Result<(), IndexSizeError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMediaElement.muted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "muted"))]
    pub fn muted(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.muted`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "muted"))]
    pub fn set_muted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.defaultMuted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "defaultMuted"))]
    pub fn default_muted(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.defaultMuted`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "defaultMuted"))]
    pub fn set_default_muted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.loading`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMediaElement.loading`).
    #[cfg_attr(rydshift, rydshift::web(getter = "loading"))]
    pub fn loading(&self, feature: crate::features::HtmlMediaElementLoading) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.loading`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMediaElement.loading`).
    #[cfg_attr(rydshift, rydshift::web(setter = "loading"))]
    pub fn set_loading(&self, feature: crate::features::HtmlMediaElementLoading, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMediaElement.audioTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.audioTracks`).
    #[cfg_attr(rydshift, rydshift::web(getter = "audioTracks"))]
    pub fn audio_tracks(
        &self,
        feature: crate::features::HtmlMediaElementAudioTracks,
    ) -> AudioTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.videoTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.videoTracks`).
    #[cfg_attr(rydshift, rydshift::web(getter = "videoTracks"))]
    pub fn video_tracks(
        &self,
        feature: crate::features::HtmlMediaElementVideoTracks,
    ) -> VideoTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.textTracks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "textTracks"))]
    pub fn text_tracks(&self) -> TextTrackList {
        match self.absent {}
    }
}

impl HtmlMediaElement {
    /// `HTMLMediaElement.addTextTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "addTextTrack"))]
    pub fn add_text_track(&self, kind: TextTrackKind) -> TextTrack {
        let _ = kind;
        match self.absent {}
    }

    /// `HTMLMediaElement.addTextTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "addTextTrack"))]
    pub fn add_text_track_with_label(&self, kind: TextTrackKind, label: &str) -> TextTrack {
        let _ = (kind, label);
        match self.absent {}
    }

    /// `HTMLMediaElement.addTextTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "addTextTrack"))]
    pub fn add_text_track_with_label_and_language(
        &self,
        kind: TextTrackKind,
        label: &str,
        language: &str,
    ) -> TextTrack {
        let _ = (kind, label, language);
        match self.absent {}
    }
}

impl HtmlMediaElement {
    /// `HTMLMediaElement.NETWORK_EMPTY`.
    pub const NETWORK_EMPTY: u16 = 0;

    /// `HTMLMediaElement.NETWORK_IDLE`.
    pub const NETWORK_IDLE: u16 = 1;

    /// `HTMLMediaElement.NETWORK_LOADING`.
    pub const NETWORK_LOADING: u16 = 2;

    /// `HTMLMediaElement.NETWORK_NO_SOURCE`.
    pub const NETWORK_NO_SOURCE: u16 = 3;

    /// `HTMLMediaElement.HAVE_NOTHING`.
    pub const HAVE_NOTHING: u16 = 0;

    /// `HTMLMediaElement.HAVE_METADATA`.
    pub const HAVE_METADATA: u16 = 1;

    /// `HTMLMediaElement.HAVE_CURRENT_DATA`.
    pub const HAVE_CURRENT_DATA: u16 = 2;

    /// `HTMLMediaElement.HAVE_FUTURE_DATA`.
    pub const HAVE_FUTURE_DATA: u16 = 3;

    /// `HTMLMediaElement.HAVE_ENOUGH_DATA`.
    pub const HAVE_ENOUGH_DATA: u16 = 4;
}

/// `MediaError`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaError).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "MediaError"))]
pub struct MediaError {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MediaError {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaError {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaError {}

impl Handle for MediaError {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaError {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "MediaError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaError {
    /// `MediaError.code`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "code"))]
    pub fn code(&self) -> u16 {
        match self.absent {}
    }

    /// `MediaError.message`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}
