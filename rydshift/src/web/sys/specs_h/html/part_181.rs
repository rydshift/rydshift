// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Global {
    /// `Global.clearTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearTimeout"))]
    pub fn clear_timeout_with_id(&self, id: i32) {
        let _ = id;
        match self.absent {}
    }

    /// `Global.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws))]
    pub fn set_interval(&self, handler: TimerHandler) -> Result<i32, JsError> {
        let _ = handler;
        match self.absent {}
    }

    /// `Global.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws))]
    pub fn set_interval_with_timeout(
        &self,
        handler: TimerHandler,
        timeout: i32,
    ) -> Result<i32, JsError> {
        let _ = (handler, timeout);
        match self.absent {}
    }

    /// `Global.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws, variadic))]
    pub fn set_interval_with_timeout_and_arguments(
        &self,
        handler: TimerHandler,
        timeout: i32,
        arguments: &[JsValue],
    ) -> Result<i32, JsError> {
        let _ = (handler, timeout, arguments);
        match self.absent {}
    }

    /// `Global.clearInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearInterval"))]
    pub fn clear_interval(&self) {
        match self.absent {}
    }

    /// `Global.clearInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearInterval"))]
    pub fn clear_interval_with_id(&self, id: i32) {
        let _ = id;
        match self.absent {}
    }

    /// `Global.queueMicrotask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "queueMicrotask"))]
    pub fn queue_microtask(&self, callback: &JsFunction) {
        let _ = callback;
        match self.absent {}
    }

    /// `Global.createImageBitmap`.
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

    /// `Global.createImageBitmap`.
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

    /// `Global.createImageBitmap`.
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
}

impl Global {
    /// `Global.createImageBitmap`.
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

    /// `Global.structuredClone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "structuredClone", throws))]
    pub fn structured_clone(&self, value: &JsValue) -> Result<JsValue, DataCloneError> {
        let _ = value;
        match self.absent {}
    }

    /// `Global.structuredClone`.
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

/// The dictionary `FocusOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct FocusOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preventScroll"))]
    pub prevent_scroll: Option<bool>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "focusVisible"))]
    pub focus_visible: Option<bool>,
}

/// The dictionary `ParseHTMLUnsafeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ParseHtmlUnsafeOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sanitizer"))]
    pub sanitizer: Option<SanitizerOrSanitizerConfigOrSanitizerPresets>,
}

/// The dictionary `SetHTMLOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SetHtmlOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sanitizer"))]
    pub sanitizer: Option<SanitizerOrSanitizerConfigOrSanitizerPresets>,
}

/// The enumeration `DocumentReadyState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DocumentReadyState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "loading"))]
    Loading,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "interactive"))]
    Interactive,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "complete"))]
    Complete,
}

/// The enumeration `DocumentVisibilityState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DocumentVisibilityState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "hidden"))]
    Hidden,
}

/// The dictionary `SetHTMLUnsafeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SetHtmlUnsafeOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sanitizer"))]
    pub sanitizer: Option<SanitizerOrSanitizerConfigOrSanitizerPresets>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "runScripts"))]
    pub run_scripts: Option<bool>,
}
