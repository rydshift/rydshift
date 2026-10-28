// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.clearInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearInterval"))]
    pub fn clear_interval(&self) {
        match self.absent {}
    }

    /// `WorkerGlobalScope.clearInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearInterval"))]
    pub fn clear_interval_with_id(&self, id: i32) {
        let _ = id;
        match self.absent {}
    }

    /// `WorkerGlobalScope.queueMicrotask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "queueMicrotask"))]
    pub fn queue_microtask(&self, callback: &JsFunction) {
        let _ = callback;
        match self.absent {}
    }

    /// `WorkerGlobalScope.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createImageBitmap", throws, promise)
    )]
    pub fn create_image_bitmap_with_image_bitmap_source(
        &self,
        image: ImageBitmapSource,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = image;
        match self.absent {}
    }

    /// `WorkerGlobalScope.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createImageBitmap", throws, promise)
    )]
    pub fn create_image_bitmap_with_image_bitmap_source_and_image_bitmap_options(
        &self,
        image: ImageBitmapSource,
        options: &ImageBitmapOptions,
    ) -> Promised<Result<ImageBitmap, JsError>> {
        let _ = (image, options);
        match self.absent {}
    }

    /// `WorkerGlobalScope.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createImageBitmap", throws, promise)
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

    /// `WorkerGlobalScope.createImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createImageBitmap", throws, promise)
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

    /// `WorkerGlobalScope.structuredClone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "structuredClone", throws))]
    pub fn structured_clone(&self, value: &JsValue) -> Result<JsValue, DataCloneError> {
        let _ = value;
        match self.absent {}
    }

    /// `WorkerGlobalScope.structuredClone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "structuredClone", throws))]
    pub fn structured_clone_with_options(
        &self,
        value: &JsValue,
        options: &StructuredSerializeOptions,
    ) -> Result<JsValue, DataCloneError> {
        let _ = (value, options);
        match self.absent {}
    }
}

/// `DedicatedWorkerGlobalScope`: [MDN](https://developer.mozilla.org/docs/Web/API/DedicatedWorkerGlobalScope).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DedicatedWorkerGlobalScope"))]
pub struct DedicatedWorkerGlobalScope {
    pub(in crate::web::sys) parent: WorkerGlobalScope,
}

impl std::ops::Deref for DedicatedWorkerGlobalScope {
    type Target = WorkerGlobalScope;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WorkerGlobalScope {
        &self.parent
    }
}

impl Clone for DedicatedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DedicatedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DedicatedWorkerGlobalScope {}

impl Handle for DedicatedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DedicatedWorkerGlobalScope {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "DedicatedWorkerGlobalScope")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
