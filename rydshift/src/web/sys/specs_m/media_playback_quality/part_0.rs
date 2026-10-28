// What `media-playback-quality` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlVideoElement {
    /// `HTMLVideoElement.getVideoPlaybackQuality`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVideoPlaybackQuality"))]
    pub fn get_video_playback_quality(&self) -> VideoPlaybackQuality {
        match self.absent {}
    }
}

/// `VideoPlaybackQuality`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoPlaybackQuality).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoPlaybackQuality"))]
pub struct VideoPlaybackQuality {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for VideoPlaybackQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoPlaybackQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoPlaybackQuality {}

impl Handle for VideoPlaybackQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoPlaybackQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoPlaybackQuality"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoPlaybackQuality {
    /// `VideoPlaybackQuality.creationTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "creationTime"))]
    pub fn creation_time(&self) -> f64 {
        match self.absent {}
    }

    /// `VideoPlaybackQuality.droppedVideoFrames`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "droppedVideoFrames"))]
    pub fn dropped_video_frames(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoPlaybackQuality.totalVideoFrames`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "totalVideoFrames"))]
    pub fn total_video_frames(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoPlaybackQuality.corruptedVideoFrames`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.VideoPlaybackQuality.corruptedVideoFrames`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "corruptedVideoFrames"))]
    pub fn corrupted_video_frames(
        &self,
        feature: crate::web::sys::features::VideoPlaybackQualityCorruptedVideoFrames,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }
}
