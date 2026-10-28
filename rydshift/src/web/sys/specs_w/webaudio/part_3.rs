// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioContext {
    /// `AudioContext.getOutputTimestamp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getOutputTimestamp"))]
    pub fn get_output_timestamp(&self) -> AudioTimestamp {
        match self.absent {}
    }

    /// `AudioContext.resume`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resume", throws, promise))]
    pub fn resume(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `AudioContext.suspend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "suspend", throws, promise))]
    pub fn suspend(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `AudioContext.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `AudioContext.setSinkId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.setSinkId`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSinkId", throws, promise))]
    pub fn set_sink_id(
        &self,
        feature: crate::web::sys::features::AudioContextSetSinkId,
        sink_id: StringOrAudioSinkOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, sink_id);
        match self.absent {}
    }

    /// `AudioContext.createMediaElementSource`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createMediaElementSource", throws)
    )]
    pub fn create_media_element_source(
        &self,
        media_element: &HtmlMediaElement,
    ) -> Result<MediaElementAudioSourceNode, JsError> {
        let _ = media_element;
        match self.absent {}
    }

    /// `AudioContext.createMediaStreamSource`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createMediaStreamSource", throws)
    )]
    pub fn create_media_stream_source(
        &self,
        media_stream: &MediaStream,
    ) -> Result<MediaStreamAudioSourceNode, JsError> {
        let _ = media_stream;
        match self.absent {}
    }

    /// `AudioContext.createMediaStreamTrackSource`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioContext.createMediaStreamTrackSource`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createMediaStreamTrackSource"))]
    pub fn create_media_stream_track_source(
        &self,
        feature: crate::web::sys::features::AudioContextCreateMediaStreamTrackSource,
        media_stream_track: &MediaStreamTrack,
    ) -> MediaStreamTrackAudioSourceNode {
        let _ = (feature, media_stream_track);
        match self.absent {}
    }

    /// `AudioContext.createMediaStreamDestination`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createMediaStreamDestination", throws)
    )]
    pub fn create_media_stream_destination(
        &self,
    ) -> Result<MediaStreamAudioDestinationNode, JsError> {
        match self.absent {}
    }
}

/// `AudioSinkInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioSinkInfo).
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioSinkInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioSinkInfo"))]
pub struct AudioSinkInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AudioSinkInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioSinkInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioSinkInfo {}

impl Handle for AudioSinkInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioSinkInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioSinkInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioSinkInfo {
    /// `AudioSinkInfo.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioSinkInfo.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> AudioSinkType {
        match self.absent {}
    }
}

/// `OfflineAudioContext`: [MDN](https://developer.mozilla.org/docs/Web/API/OfflineAudioContext).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OfflineAudioContext"))]
pub struct OfflineAudioContext {
    pub(in crate::web::sys) parent: BaseAudioContext,
}

impl std::ops::Deref for OfflineAudioContext {
    type Target = BaseAudioContext;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &BaseAudioContext {
        &self.parent
    }
}

impl Clone for OfflineAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OfflineAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OfflineAudioContext {}

impl Handle for OfflineAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OfflineAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OfflineAudioContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
