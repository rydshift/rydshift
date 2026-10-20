// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EncodedAudioChunk`: [MDN](https://developer.mozilla.org/docs/Web/API/EncodedAudioChunk).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk`).
#[cfg_attr(rydshift, rydshift::host(interface = "EncodedAudioChunk"))]
pub struct EncodedAudioChunk {
    pub(in crate::sys) absent: Absent,
}

impl Clone for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EncodedAudioChunk {}

impl Handle for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EncodedAudioChunk {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "EncodedAudioChunk"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EncodedAudioChunk {
    /// `new EncodedAudioChunk(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.EncodedAudioChunk`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "EncodedAudioChunk", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::EncodedAudioChunk,
        init: &EncodedAudioChunkInit,
    ) -> Result<EncodedAudioChunk, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `EncodedAudioChunk.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> EncodedAudioChunkType {
        match self.absent {}
    }

    /// `EncodedAudioChunk.timestamp`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.timestamp`).
    #[cfg_attr(rydshift, rydshift::host(getter = "timestamp"))]
    pub fn timestamp(&self) -> i64 {
        match self.absent {}
    }

    /// `EncodedAudioChunk.duration`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.duration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "duration"))]
    pub fn duration(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `EncodedAudioChunk.byteLength`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.byteLength`).
    #[cfg_attr(rydshift, rydshift::host(getter = "byteLength"))]
    pub fn byte_length(&self) -> u32 {
        match self.absent {}
    }

    /// `EncodedAudioChunk.copyTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk.copyTo`).
    #[cfg_attr(rydshift, rydshift::host(method = "copyTo", throws))]
    pub fn copy_to(&self, destination: &[u8]) -> Result<(), TypeError> {
        let _ = destination;
        match self.absent {}
    }
}

/// `EncodedVideoChunk`: [MDN](https://developer.mozilla.org/docs/Web/API/EncodedVideoChunk).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk`).
#[cfg_attr(rydshift, rydshift::host(interface = "EncodedVideoChunk"))]
pub struct EncodedVideoChunk {
    pub(in crate::sys) absent: Absent,
}

impl Clone for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EncodedVideoChunk {}

impl Handle for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EncodedVideoChunk {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "EncodedVideoChunk"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
