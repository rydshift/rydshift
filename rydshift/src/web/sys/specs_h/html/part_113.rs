// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvas {
    /// `new OffscreenCanvas(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "OffscreenCanvas"))]
    pub fn new(scope: &Global, width: u64, height: u64) -> OffscreenCanvas {
        let _ = (width, height);
        match scope.absent {}
    }

    /// `OffscreenCanvas.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u64 {
        match self.absent {}
    }

    /// `OffscreenCanvas.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: u64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvas.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u64 {
        match self.absent {}
    }

    /// `OffscreenCanvas.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: u64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvas.getContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContext", throws))]
    pub fn get_context(
        &self,
        context_id: OffscreenRenderingContextId,
    ) -> Result<Option<OffscreenRenderingContext>, JsError> {
        let _ = context_id;
        match self.absent {}
    }

    /// `OffscreenCanvas.getContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContext", throws))]
    pub fn get_context_with_options(
        &self,
        context_id: OffscreenRenderingContextId,
        options: &JsValue,
    ) -> Result<Option<OffscreenRenderingContext>, JsError> {
        let _ = (context_id, options);
        match self.absent {}
    }

    /// `OffscreenCanvas.transferToImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transferToImageBitmap", throws))]
    pub fn transfer_to_image_bitmap(&self) -> Result<ImageBitmap, InvalidStateError> {
        match self.absent {}
    }

    /// `OffscreenCanvas.convertToBlob`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "convertToBlob", throws, promise)
    )]
    pub fn convert_to_blob(&self) -> Promised<Result<Blob, JsError>> {
        match self.absent {}
    }

    /// `OffscreenCanvas.convertToBlob`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "convertToBlob", throws, promise)
    )]
    pub fn convert_to_blob_with_options(
        &self,
        options: &ImageEncodeOptions,
    ) -> Promised<Result<Blob, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

impl OffscreenCanvas {
    /// `OffscreenCanvas.oncontextlost`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvas.contextlost_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncontextlost"))]
    pub fn oncontextlost(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasOncontextlost,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvas.oncontextlost`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvas.contextlost_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncontextlost"))]
    pub fn set_oncontextlost(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasOncontextlost,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvas.oncontextrestored`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvas.contextrestored_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncontextrestored"))]
    pub fn oncontextrestored(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasOncontextrestored,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvas.oncontextrestored`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvas.contextrestored_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncontextrestored"))]
    pub fn set_oncontextrestored(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasOncontextrestored,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `OffscreenCanvasRenderingContext2D`: [MDN](https://developer.mozilla.org/docs/Web/API/OffscreenCanvasRenderingContext2D).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "OffscreenCanvasRenderingContext2D")
)]
pub struct OffscreenCanvasRenderingContext2D {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OffscreenCanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OffscreenCanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OffscreenCanvasRenderingContext2D {}

impl Handle for OffscreenCanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OffscreenCanvasRenderingContext2D {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "OffscreenCanvasRenderingContext2D")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `OffscreenCanvasRenderingContext2D::draw_image_with_canvas_image_source_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct OffscreenCanvasRenderingContext2DDrawImageArguments {
    pub image: CanvasImageSource,
    pub sx: f64,
    pub sy: f64,
    pub sw: f64,
    pub sh: f64,
    pub dx: f64,
    pub dy: f64,
    pub dw: f64,
    pub dh: f64,
}

/// The arguments of `OffscreenCanvasRenderingContext2D::put_image_data_with_image_data_and_long_and_long_and_long_and_long_and_long_and_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct OffscreenCanvasRenderingContext2DPutImageDataArguments<'a> {
    pub image_data: &'a ImageData,
    pub dx: i32,
    pub dy: i32,
    pub dirty_x: i32,
    pub dirty_y: i32,
    pub dirty_width: i32,
    pub dirty_height: i32,
}
