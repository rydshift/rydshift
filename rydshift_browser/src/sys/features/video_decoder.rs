// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `VideoDecoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoDecoder {
    _detected: (),
}

impl VideoDecoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoDecoder"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoDecoder.ondequeue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.dequeue_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoDecoderOndequeue {
    _detected: (),
}

impl VideoDecoderOndequeue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoDecoder.ondequeue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioEncoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioEncoder {
    _detected: (),
}

impl AudioEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioEncoder"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioEncoder.ondequeue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.dequeue_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioEncoderOndequeue {
    _detected: (),
}

impl AudioEncoderOndequeue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioEncoder.ondequeue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoEncoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoEncoder {
    _detected: (),
}

impl VideoEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoEncoder"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoEncoder.ondequeue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.dequeue_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoEncoderOndequeue {
    _detected: (),
}

impl VideoEncoderOndequeue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoEncoder.ondequeue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EncodedAudioChunk`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EncodedAudioChunk {
    _detected: (),
}

impl EncodedAudioChunk {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EncodedAudioChunk"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EncodedVideoChunk`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EncodedVideoChunk {
    _detected: (),
}

impl EncodedVideoChunk {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EncodedVideoChunk"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioData`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioData {
    _detected: (),
}

impl AudioData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioData"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoFrame`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoFrame {
    _detected: (),
}

impl VideoFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoFrame"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoFrame.rotation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.rotation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoFrameRotation {
    _detected: (),
}

impl VideoFrameRotation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoFrame.rotation"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
