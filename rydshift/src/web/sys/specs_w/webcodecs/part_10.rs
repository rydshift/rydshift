// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ImageDecoder {
    /// `new ImageDecoder(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.ImageDecoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageDecoder", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::ImageDecoder,
        init: &ImageDecoderInit,
    ) -> Result<ImageDecoder, ImageDecoderConstructorError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `ImageDecoder.type`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `ImageDecoder.complete`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.complete`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "complete"))]
    pub fn complete(&self) -> bool {
        match self.absent {}
    }

    /// `ImageDecoder.completed`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.completed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "completed", throws, promise))]
    pub fn completed(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ImageDecoder.tracks`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.tracks`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tracks"))]
    pub fn tracks(&self) -> ImageTrackList {
        match self.absent {}
    }

    /// `ImageDecoder.decode`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.decode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws, promise))]
    pub fn decode(&self) -> Promised<Result<ImageDecodeResult, JsError>> {
        match self.absent {}
    }

    /// `ImageDecoder.decode`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.decode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws, promise))]
    pub fn decode_with_options(
        &self,
        options: &ImageDecodeOptions,
    ) -> Promised<Result<ImageDecodeResult, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `ImageDecoder.reset`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `ImageDecoder.close`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `ImageDecoder.isTypeSupported`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder.isTypeSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "ImageDecoder.isTypeSupported", throws, promise)
    )]
    pub fn is_type_supported(
        scope: &Global,
        feature: crate::web::sys::features::ImageDecoder,
        type_: &str,
    ) -> Promised<Result<bool, TypeError>> {
        let _ = (feature, type_);
        match scope.absent {}
    }
}

/// `ImageTrackList`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageTrackList).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ImageTrackList"))]
pub struct ImageTrackList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageTrackList {}

impl Handle for ImageTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageTrackList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageTrackList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ImageTrackList {
    /// `ImageTrackList.ready`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList.ready`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ready", throws, promise))]
    pub fn ready(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ImageTrackList.length`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `ImageTrackList.selectedIndex`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList.selectedIndex`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectedIndex"))]
    pub fn selected_index(&self) -> i32 {
        match self.absent {}
    }

    /// `ImageTrackList.selectedTrack`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList.selectedTrack`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectedTrack"))]
    pub fn selected_track(&self) -> Option<ImageTrack> {
        match self.absent {}
    }
}
