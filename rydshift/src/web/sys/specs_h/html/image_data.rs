// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ImageData`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageData).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ImageData"))]
pub struct ImageData {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageData {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageData {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageData {}

impl Handle for ImageData {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ImageData {
    /// `new ImageData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageData", throws))]
    pub fn new_with_unsigned_long_and_unsigned_long(
        scope: &Global,
        sw: u32,
        sh: u32,
    ) -> Result<ImageData, ImageDataConstructorError> {
        let _ = (sw, sh);
        match scope.absent {}
    }

    /// `new ImageData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageData", throws))]
    pub fn new_with_unsigned_long_and_unsigned_long_and_image_data_settings(
        scope: &Global,
        sw: u32,
        sh: u32,
        settings: &ImageDataSettings,
    ) -> Result<ImageData, ImageDataConstructorError> {
        let _ = (sw, sh, settings);
        match scope.absent {}
    }

    /// `new ImageData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageData", throws))]
    pub fn new_with_image_data_array_and_unsigned_long(
        scope: &Global,
        data: ImageDataArray,
        sw: u32,
    ) -> Result<ImageData, ImageDataConstructorError> {
        let _ = (data, sw);
        match scope.absent {}
    }

    /// `new ImageData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageData", throws))]
    pub fn new_with_image_data_array_and_unsigned_long_and_unsigned_long(
        scope: &Global,
        data: ImageDataArray,
        sw: u32,
        sh: u32,
    ) -> Result<ImageData, ImageDataConstructorError> {
        let _ = (data, sw, sh);
        match scope.absent {}
    }

    /// `new ImageData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ImageData", throws))]
    pub fn new_with_image_data_array_and_unsigned_long_and_unsigned_long_and_image_data_settings(
        scope: &Global,
        data: ImageDataArray,
        sw: u32,
        sh: u32,
        settings: &ImageDataSettings,
    ) -> Result<ImageData, ImageDataConstructorError> {
        let _ = (data, sw, sh, settings);
        match scope.absent {}
    }

    /// `ImageData.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `ImageData.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `ImageData.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> JsValue {
        match self.absent {}
    }

    /// `ImageData.pixelFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ImageData.pixelFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pixelFormat"))]
    pub fn pixel_format(
        &self,
        feature: crate::web::sys::features::ImageDataPixelFormat,
    ) -> ImageDataPixelFormat {
        let _ = feature;
        match self.absent {}
    }

    /// `ImageData.colorSpace`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageData.colorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colorSpace"))]
    pub fn color_space(
        &self,
        feature: crate::web::sys::features::ImageDataColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }
}

/// `ImageBitmap`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageBitmap).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ImageBitmap"))]
pub struct ImageBitmap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageBitmap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageBitmap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageBitmap {}

impl Handle for ImageBitmap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageBitmap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageBitmap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ImageBitmap {
    /// `ImageBitmap.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `ImageBitmap.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `ImageBitmap.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }
}
