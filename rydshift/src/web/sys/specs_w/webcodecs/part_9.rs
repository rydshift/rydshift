// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VideoColorSpace {
    /// `new VideoColorSpace(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.VideoColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoColorSpace", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::VideoColorSpace,
    ) -> Result<VideoColorSpace, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new VideoColorSpace(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.VideoColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoColorSpace", throws))]
    pub fn new_with_init(
        scope: &Global,
        feature: crate::web::sys::features::VideoColorSpace,
        init: &VideoColorSpaceInit,
    ) -> Result<VideoColorSpace, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `VideoColorSpace.primaries`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.primaries`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "primaries"))]
    pub fn primaries(&self) -> Option<VideoColorPrimaries> {
        match self.absent {}
    }

    /// `VideoColorSpace.transfer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.transfer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transfer"))]
    pub fn transfer(&self) -> Option<VideoTransferCharacteristics> {
        match self.absent {}
    }

    /// `VideoColorSpace.matrix`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.matrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "matrix"))]
    pub fn matrix(&self) -> Option<VideoMatrixCoefficients> {
        match self.absent {}
    }

    /// `VideoColorSpace.fullRange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.fullRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fullRange"))]
    pub fn full_range(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `VideoColorSpace.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> VideoColorSpaceInit {
        match self.absent {}
    }
}

/// `ImageDecoder`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageDecoder).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ImageDecoder"))]
pub struct ImageDecoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageDecoder {}

impl Handle for ImageDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageDecoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
