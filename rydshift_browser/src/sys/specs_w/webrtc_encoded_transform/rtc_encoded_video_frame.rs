// What `webrtc-encoded-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCEncodedVideoFrame`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCEncodedVideoFrame).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCEncodedVideoFrame"))]
pub struct RtcEncodedVideoFrame {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcEncodedVideoFrame {}

impl Handle for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCEncodedVideoFrame"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcEncodedVideoFrame {
    /// `new RTCEncodedVideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedVideoFrame.RTCEncodedVideoFrame`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCEncodedVideoFrame"))]
    pub fn new(scope: &Global, original_frame: &RtcEncodedVideoFrame) -> RtcEncodedVideoFrame {
        let _ = original_frame;
        match scope.absent {}
    }

    /// `new RTCEncodedVideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedVideoFrame.RTCEncodedVideoFrame`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCEncodedVideoFrame"))]
    pub fn new_with_options(
        scope: &Global,
        original_frame: &RtcEncodedVideoFrame,
        options: &RtcEncodedVideoFrameOptions,
    ) -> RtcEncodedVideoFrame {
        let _ = (original_frame, options);
        match scope.absent {}
    }

    /// `RTCEncodedVideoFrame.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> EncodedVideoChunkType {
        match self.absent {}
    }

    /// `RTCEncodedVideoFrame.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `RTCEncodedVideoFrame.data`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "data"))]
    pub fn set_data(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCEncodedVideoFrame.getMetadata`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getMetadata"))]
    pub fn get_metadata(&self) -> RtcEncodedVideoFrameMetadata {
        match self.absent {}
    }
}

/// `RTCEncodedAudioFrame`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCEncodedAudioFrame).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCEncodedAudioFrame"))]
pub struct RtcEncodedAudioFrame {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcEncodedAudioFrame {}

impl Handle for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCEncodedAudioFrame"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcEncodedAudioFrame {
    /// `new RTCEncodedAudioFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedAudioFrame.RTCEncodedAudioFrame`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCEncodedAudioFrame"))]
    pub fn new(scope: &Global, original_frame: &RtcEncodedAudioFrame) -> RtcEncodedAudioFrame {
        let _ = original_frame;
        match scope.absent {}
    }

    /// `new RTCEncodedAudioFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedAudioFrame.RTCEncodedAudioFrame`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCEncodedAudioFrame"))]
    pub fn new_with_options(
        scope: &Global,
        original_frame: &RtcEncodedAudioFrame,
        options: &RtcEncodedAudioFrameOptions,
    ) -> RtcEncodedAudioFrame {
        let _ = (original_frame, options);
        match scope.absent {}
    }

    /// `RTCEncodedAudioFrame.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `RTCEncodedAudioFrame.data`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "data"))]
    pub fn set_data(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCEncodedAudioFrame.getMetadata`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getMetadata"))]
    pub fn get_metadata(&self) -> RtcEncodedAudioFrameMetadata {
        match self.absent {}
    }
}
