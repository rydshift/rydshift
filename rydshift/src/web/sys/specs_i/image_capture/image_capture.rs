// What `image-capture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ImageCapture`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageCapture).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ImageCapture"))]
pub struct ImageCapture {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageCapture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageCapture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageCapture {}

impl Handle for ImageCapture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageCapture {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageCapture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ImageCapture {
    /// `new ImageCapture(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.ImageCapture`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageCapture", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::ImageCapture,
        video_track: &MediaStreamTrack,
    ) -> Result<ImageCapture, JsError> {
        let _ = (feature, video_track);
        match scope.absent {}
    }

    /// `ImageCapture.takePhoto`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.takePhoto`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takePhoto", throws, promise))]
    pub fn take_photo(
        &self,
        feature: crate::web::sys::features::ImageCaptureTakePhoto,
    ) -> Promised<Result<Blob, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ImageCapture.takePhoto`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.takePhoto`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takePhoto", throws, promise))]
    pub fn take_photo_with_photo_settings(
        &self,
        feature: crate::web::sys::features::ImageCaptureTakePhoto,
        photo_settings: &PhotoSettings,
    ) -> Promised<Result<Blob, JsError>> {
        let _ = (feature, photo_settings);
        match self.absent {}
    }

    /// `ImageCapture.getPhotoCapabilities`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.getPhotoCapabilities`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getPhotoCapabilities", throws, promise)
    )]
    pub fn get_photo_capabilities(&self) -> Promised<Result<PhotoCapabilities, JsError>> {
        match self.absent {}
    }

    /// `ImageCapture.getPhotoSettings`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.getPhotoSettings`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getPhotoSettings", throws, promise)
    )]
    pub fn get_photo_settings(
        &self,
        feature: crate::web::sys::features::ImageCaptureGetPhotoSettings,
    ) -> Promised<Result<PhotoSettings, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ImageCapture.grabFrame`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.grabFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "grabFrame", throws, promise))]
    pub fn grab_frame(
        &self,
        feature: crate::web::sys::features::ImageCaptureGrabFrame,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ImageCapture.track`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.track`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> MediaStreamTrack {
        match self.absent {}
    }
}

/// The dictionary `PhotoSettings`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PhotoSettings {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fillLightMode"))]
    pub fill_light_mode: Option<FillLightMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "imageHeight"))]
    pub image_height: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "imageWidth"))]
    pub image_width: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "redEyeReduction"))]
    pub red_eye_reduction: Option<bool>,
}

/// The dictionary `PhotoCapabilities`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PhotoCapabilities {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "redEyeReduction"))]
    pub red_eye_reduction: Option<RedEyeReduction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "imageHeight"))]
    pub image_height: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "imageWidth"))]
    pub image_width: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fillLightMode"))]
    pub fill_light_mode: Option<Vec<FillLightMode>>,
}

/// The enumeration `RedEyeReduction`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RedEyeReduction {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "controllable"))]
    Controllable,
}

/// The dictionary `MediaSettingsRange`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaSettingsRange {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "max"))]
    pub max: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "min"))]
    pub min: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "step"))]
    pub step: Option<f64>,
}

/// The enumeration `FillLightMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FillLightMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "off"))]
    Off,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "flash"))]
    Flash,
}

/// The dictionary `Point2D`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct Point2D {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "y"))]
    pub y: Option<f64>,
}
