// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VideoEncoder {
    /// `VideoEncoder.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `VideoEncoder.isConfigSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.isConfigSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "VideoEncoder.isConfigSupported", throws, promise)
    )]
    pub fn is_config_supported(
        scope: &Global,
        feature: crate::web::sys::features::VideoEncoder,
        config: &VideoEncoderConfig,
    ) -> Promised<Result<VideoEncoderSupport, JsError>> {
        let _ = (feature, config);
        match scope.absent {}
    }
}

/// `EncodedAudioChunk`: [MDN](https://developer.mozilla.org/docs/Web/API/EncodedAudioChunk).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EncodedAudioChunk"))]
pub struct EncodedAudioChunk {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EncodedAudioChunk {}

impl Handle for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EncodedAudioChunk"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EncodedAudioChunk {
    /// `new EncodedAudioChunk(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.EncodedAudioChunk`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "EncodedAudioChunk", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::EncodedAudioChunk,
        init: &EncodedAudioChunkInit,
    ) -> Result<EncodedAudioChunk, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `EncodedAudioChunk.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> EncodedAudioChunkType {
        match self.absent {}
    }

    /// `EncodedAudioChunk.timestamp`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.timestamp`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timestamp"))]
    pub fn timestamp(&self) -> i64 {
        match self.absent {}
    }

    /// `EncodedAudioChunk.duration`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.duration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `EncodedAudioChunk.byteLength`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.byteLength`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "byteLength"))]
    pub fn byte_length(&self) -> u32 {
        match self.absent {}
    }

    /// `EncodedAudioChunk.copyTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.copyTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTo", throws))]
    pub fn copy_to(&self, destination: &[u8]) -> Result<(), TypeError> {
        let _ = destination;
        match self.absent {}
    }
}

/// `EncodedVideoChunk`: [MDN](https://developer.mozilla.org/docs/Web/API/EncodedVideoChunk).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EncodedVideoChunk"))]
pub struct EncodedVideoChunk {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EncodedVideoChunk {}

impl Handle for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EncodedVideoChunk"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
