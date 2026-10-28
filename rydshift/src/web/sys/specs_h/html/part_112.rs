// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Path2D {
    /// `Path2D.rect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rect"))]
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `Path2D.roundRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "roundRect", throws))]
    pub fn round_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<(), RangeError> {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `Path2D.roundRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "roundRect", throws))]
    pub fn round_rect_with_radii(
        &self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        radii: UnrestrictedDoubleOrDomPointInitOrValueSequence,
    ) -> Result<(), RangeError> {
        let _ = (x, y, w, h, radii);
        match self.absent {}
    }

    /// `Path2D.arc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arc", throws))]
    pub fn arc(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
    ) -> Result<(), JsError> {
        let _ = (x, y, radius, start_angle, end_angle);
        match self.absent {}
    }

    /// `Path2D.arc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arc", throws))]
    pub fn arc_with_counterclockwise(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    ) -> Result<(), JsError> {
        let _ = (x, y, radius, start_angle, end_angle, counterclockwise);
        match self.absent {}
    }

    /// `Path2D.ellipse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "ellipse", throws))]
    pub fn ellipse(&self, arguments: Path2DEllipseArguments) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `Path2D.ellipse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "ellipse", throws))]
    pub fn ellipse_with_counterclockwise(
        &self,
        arguments: Path2DEllipseCounterclockwiseArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }
}

/// `ImageBitmapRenderingContext`: [MDN](https://developer.mozilla.org/docs/Web/API/ImageBitmapRenderingContext).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "ImageBitmapRenderingContext")
)]
pub struct ImageBitmapRenderingContext {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ImageBitmapRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ImageBitmapRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ImageBitmapRenderingContext {}

impl Handle for ImageBitmapRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ImageBitmapRenderingContext {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ImageBitmapRenderingContext")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ImageBitmapRenderingContext {
    /// `ImageBitmapRenderingContext.canvas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElementOrOffscreenCanvas {
        match self.absent {}
    }

    /// `ImageBitmapRenderingContext.transferFromImageBitmap`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "transferFromImageBitmap", throws)
    )]
    pub fn transfer_from_image_bitmap(
        &self,
        bitmap: Option<&ImageBitmap>,
    ) -> Result<(), InvalidStateError> {
        let _ = bitmap;
        match self.absent {}
    }
}

/// `OffscreenCanvas`: [MDN](https://developer.mozilla.org/docs/Web/API/OffscreenCanvas).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OffscreenCanvas"))]
pub struct OffscreenCanvas {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for OffscreenCanvas {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for OffscreenCanvas {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OffscreenCanvas {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OffscreenCanvas {}

impl Handle for OffscreenCanvas {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OffscreenCanvas {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OffscreenCanvas"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
