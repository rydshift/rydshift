// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgsvgElement {
    /// `SVGSVGElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGSVGElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGSVGElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGSVGElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGSVGElement.currentScale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentScale"))]
    pub fn current_scale(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGSVGElement.currentScale`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "currentScale"))]
    pub fn set_current_scale(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.deselectAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deselectAll"))]
    pub fn deselect_all(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.createSVGNumber`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGNumber"))]
    pub fn create_svg_number(&self) -> SvgNumber {
        match self.absent {}
    }

    /// `SVGSVGElement.createSVGLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGLength"))]
    pub fn create_svg_length(&self) -> SvgLength {
        match self.absent {}
    }

    /// `SVGSVGElement.createSVGAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGAngle"))]
    pub fn create_svg_angle(&self) -> SvgAngle {
        match self.absent {}
    }
}

impl SvgsvgElement {
    /// `SVGSVGElement.createSVGTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGTransform"))]
    pub fn create_svg_transform(&self) -> SvgTransform {
        match self.absent {}
    }

    /// `SVGSVGElement.createSVGTransformFromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGTransformFromMatrix"))]
    pub fn create_svg_transform_from_matrix(&self) -> SvgTransform {
        match self.absent {}
    }

    /// `SVGSVGElement.createSVGTransformFromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGTransformFromMatrix"))]
    pub fn create_svg_transform_from_matrix_with_matrix(
        &self,
        matrix: &DomMatrix2DInit,
    ) -> SvgTransform {
        let _ = matrix;
        match self.absent {}
    }

    /// `SVGSVGElement.getElementById`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementById"))]
    pub fn get_element_by_id(&self, element_id: &str) -> Option<Element> {
        let _ = element_id;
        match self.absent {}
    }

    /// `SVGSVGElement.suspendRedraw`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.suspendRedraw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "suspendRedraw"))]
    pub fn suspend_redraw(&self, max_wait_milliseconds: u32) -> u32 {
        let _ = max_wait_milliseconds;
        match self.absent {}
    }

    /// `SVGSVGElement.unsuspendRedraw`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.unsuspendRedraw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unsuspendRedraw"))]
    pub fn unsuspend_redraw(&self, suspend_handle_id: u32) {
        let _ = suspend_handle_id;
        match self.absent {}
    }

    /// `SVGSVGElement.unsuspendRedrawAll`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.unsuspendRedrawAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unsuspendRedrawAll"))]
    pub fn unsuspend_redraw_all(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.forceRedraw`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.forceRedraw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forceRedraw"))]
    pub fn force_redraw(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.viewBox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewBox"))]
    pub fn view_box(&self) -> SvgAnimatedRect {
        match self.absent {}
    }

    /// `SVGSVGElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }
}

/// `SVGGElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGGElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGGElement"))]
pub struct SvggElement {
    pub(in crate::web::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvggElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvggElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvggElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvggElement {}

impl Handle for SvggElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvggElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGGElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
