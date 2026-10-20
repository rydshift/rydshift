// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl EncodedVideoChunk {
    /// `new EncodedVideoChunk(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk.EncodedVideoChunk`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "EncodedVideoChunk", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::EncodedVideoChunk,
        init: &EncodedVideoChunkInit,
    ) -> Result<EncodedVideoChunk, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `EncodedVideoChunk.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> EncodedVideoChunkType {
        match self.absent {}
    }

    /// `EncodedVideoChunk.timestamp`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk.timestamp`).
    #[cfg_attr(rydshift, rydshift::host(getter = "timestamp"))]
    pub fn timestamp(&self) -> i64 {
        match self.absent {}
    }

    /// `EncodedVideoChunk.duration`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk.duration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "duration"))]
    pub fn duration(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `EncodedVideoChunk.byteLength`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk.byteLength`).
    #[cfg_attr(rydshift, rydshift::host(getter = "byteLength"))]
    pub fn byte_length(&self) -> u32 {
        match self.absent {}
    }

    /// `EncodedVideoChunk.copyTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk.copyTo`).
    #[cfg_attr(rydshift, rydshift::host(method = "copyTo", throws))]
    pub fn copy_to(&self, destination: &[u8]) -> Result<(), TypeError> {
        let _ = destination;
        match self.absent {}
    }
}

/// `AudioData`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioData).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData`).
#[cfg_attr(rydshift, rydshift::host(interface = "AudioData"))]
pub struct AudioData {
    pub(in crate::sys) absent: Absent,
}

impl Clone for AudioData {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioData {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioData {}

impl Handle for AudioData {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioData {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AudioData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
