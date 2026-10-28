// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ImageTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageTrack).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ImageTrack"))]
pub struct ImageTrack {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageTrack {}

impl Handle for ImageTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageTrack"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ImageTrack {
    /// `ImageTrack.animated`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack.animated`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animated"))]
    pub fn animated(&self) -> bool {
        match self.absent {}
    }

    /// `ImageTrack.frameCount`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack.frameCount`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frameCount"))]
    pub fn frame_count(&self) -> u32 {
        match self.absent {}
    }

    /// `ImageTrack.repetitionCount`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack.repetitionCount`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "repetitionCount"))]
    pub fn repetition_count(&self) -> f32 {
        match self.absent {}
    }

    /// `ImageTrack.selected`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack.selected`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selected"))]
    pub fn selected(&self) -> bool {
        match self.absent {}
    }

    /// `ImageTrack.selected`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack.selected`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selected"))]
    pub fn set_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// The dictionary `AudioDecoderInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioDecoderInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "output"))]
    pub output: JsFunction,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: JsFunction,
}

/// The enumeration `CodecState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CodecState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unconfigured"))]
    Unconfigured,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "configured"))]
    Configured,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
}

/// The dictionary `AudioDecoderConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioDecoderConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "codec"))]
    pub codec: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleRate"))]
    pub sample_rate: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "numberOfChannels"))]
    pub number_of_channels: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "description"))]
    pub description: Option<Vec<u8>>,
}

/// The dictionary `AudioDecoderSupport`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioDecoderSupport {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "config"))]
    pub config: Option<AudioDecoderConfig>,
}

/// The dictionary `VideoDecoderInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct VideoDecoderInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "output"))]
    pub output: JsFunction,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: JsFunction,
}

/// The dictionary `VideoDecoderConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct VideoDecoderConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "codec"))]
    pub codec: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "description"))]
    pub description: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "codedWidth"))]
    pub coded_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "codedHeight"))]
    pub coded_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayAspectWidth"))]
    pub display_aspect_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayAspectHeight"))]
    pub display_aspect_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<VideoColorSpaceInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hardwareAcceleration"))]
    pub hardware_acceleration: Option<HardwareAcceleration>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "optimizeForLatency"))]
    pub optimize_for_latency: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rotation"))]
    pub rotation: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "flip"))]
    pub flip: Option<bool>,
}

/// The dictionary `VideoDecoderSupport`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoDecoderSupport {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "config"))]
    pub config: Option<VideoDecoderConfig>,
}

/// The dictionary `AudioEncoderInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioEncoderInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "output"))]
    pub output: JsFunction,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: JsFunction,
}
