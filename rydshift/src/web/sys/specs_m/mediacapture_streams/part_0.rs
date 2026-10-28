// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.mediaDevices`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mediaDevices", throws))]
    pub fn media_devices(&self) -> Result<MediaDevices, JsError> {
        match self.absent {}
    }
}

/// `MediaStream`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaStream"))]
pub struct MediaStream {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaStream {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStream {}

impl Handle for MediaStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStream {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStream {
    /// `new MediaStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaStream"))]
    pub fn new(scope: &Window) -> MediaStream {
        match scope.absent {}
    }

    /// `new MediaStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaStream"))]
    pub fn new_with_media_stream(scope: &Window, stream: &MediaStream) -> MediaStream {
        let _ = stream;
        match scope.absent {}
    }

    /// `new MediaStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaStream"))]
    pub fn new_with_media_stream_track_sequence(
        scope: &Window,
        tracks: &[MediaStreamTrack],
    ) -> MediaStream {
        let _ = tracks;
        match scope.absent {}
    }

    /// `MediaStream.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `MediaStream.getAudioTracks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAudioTracks"))]
    pub fn get_audio_tracks(&self) -> Vec<MediaStreamTrack> {
        match self.absent {}
    }

    /// `MediaStream.getVideoTracks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVideoTracks"))]
    pub fn get_video_tracks(&self) -> Vec<MediaStreamTrack> {
        match self.absent {}
    }

    /// `MediaStream.getTracks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTracks"))]
    pub fn get_tracks(&self) -> Vec<MediaStreamTrack> {
        match self.absent {}
    }

    /// `MediaStream.getTrackById`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTrackById"))]
    pub fn get_track_by_id(&self, track_id: &str) -> Option<MediaStreamTrack> {
        let _ = track_id;
        match self.absent {}
    }

    /// `MediaStream.addTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addTrack"))]
    pub fn add_track(&self, track: &MediaStreamTrack) {
        let _ = track;
        match self.absent {}
    }

    /// `MediaStream.removeTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeTrack"))]
    pub fn remove_track(&self, track: &MediaStreamTrack) {
        let _ = track;
        match self.absent {}
    }
}

impl MediaStream {
    /// `MediaStream.clone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone"))]
    pub fn clone_media_stream(&self) -> MediaStream {
        match self.absent {}
    }

    /// `MediaStream.active`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "active"))]
    pub fn active(&self) -> bool {
        match self.absent {}
    }

    /// `MediaStream.onaddtrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaddtrack"))]
    pub fn onaddtrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaStream.onaddtrack`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaddtrack"))]
    pub fn set_onaddtrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaStream.onremovetrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onremovetrack"))]
    pub fn onremovetrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaStream.onremovetrack`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onremovetrack"))]
    pub fn set_onremovetrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
