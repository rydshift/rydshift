// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.clearInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clearInterval"))]
    pub fn clear_interval_with_id(&self, id: i32) {
        let _ = id;
        match self.absent {}
    }

    /// `Window.queueMicrotask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "queueMicrotask"))]
    pub fn queue_microtask(&self, callback: &JsFunction) {
        let _ = callback;
        match self.absent {}
    }

    /// `Window.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createImageBitmap", throws, promise)
    )]
    pub fn create_image_bitmap_with_image_bitmap_source(
        &self,
        image: ImageBitmapSource,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = image;
        match self.absent {}
    }

    /// `Window.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createImageBitmap", throws, promise)
    )]
    pub fn create_image_bitmap_with_image_bitmap_source_and_image_bitmap_options(
        &self,
        image: ImageBitmapSource,
        options: &ImageBitmapOptions,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = (image, options);
        match self.absent {}
    }

    /// `Window.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createImageBitmap", throws, promise)
    )]
    pub fn create_image_bitmap_with_image_bitmap_source_and_long_and_long_and_long_and_long(
        &self,
        image: ImageBitmapSource,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = (image, sx, sy, sw, sh);
        match self.absent {}
    }

    /// `Window.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createImageBitmap", throws, promise)
    )]
    pub fn create_image_bitmap_with_image_bitmap_source_and_long_and_long_and_long_and_long_and_image_bitmap_options(
        &self,
        image: ImageBitmapSource,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        options: &ImageBitmapOptions,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = (image, sx, sy, sw, sh, options);
        match self.absent {}
    }

    /// `Window.structuredClone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "structuredClone", throws))]
    pub fn structured_clone(&self, value: &JsValue) -> Result<JsValue, DataCloneError> {
        let _ = value;
        match self.absent {}
    }

    /// `Window.structuredClone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "structuredClone", throws))]
    pub fn structured_clone_with_options(
        &self,
        value: &JsValue,
        options: &StructuredSerializeOptions,
    ) -> Result<JsValue, DataCloneError> {
        let _ = (value, options);
        match self.absent {}
    }

    /// `Window.requestAnimationFrame`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "requestAnimationFrame", throws))]
    pub fn request_animation_frame(&self, callback: &JsFunction) -> Result<u32, NotSupportedError> {
        let _ = callback;
        match self.absent {}
    }

    /// `Window.cancelAnimationFrame`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "cancelAnimationFrame", throws))]
    pub fn cancel_animation_frame(&self, handle: u32) -> Result<(), NotSupportedError> {
        let _ = handle;
        match self.absent {}
    }
}

impl Window {
    /// `Window.sessionStorage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sessionStorage", throws))]
    pub fn session_storage(&self) -> Result<Storage, SecurityError> {
        match self.absent {}
    }

    /// `Window.localStorage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "localStorage", throws))]
    pub fn local_storage(&self) -> Result<Storage, SecurityError> {
        match self.absent {}
    }
}

/// `BarProp`: [MDN](https://developer.mozilla.org/docs/Web/API/BarProp).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "BarProp"))]
pub struct BarProp {
    pub(in crate::sys) absent: Absent,
}

impl Clone for BarProp {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BarProp {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BarProp {}

impl Handle for BarProp {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BarProp {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "BarProp"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BarProp {
    /// `BarProp.visible`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "visible"))]
    pub fn visible(&self) -> bool {
        match self.absent {}
    }
}

/// `Location`: [MDN](https://developer.mozilla.org/docs/Web/API/Location).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Location"))]
pub struct Location {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Location {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Location {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Location {}

impl Handle for Location {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Location {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Location"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
