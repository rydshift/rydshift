// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGPolygonElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGPolygonElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGPolygonElement"))]
pub struct SvgPolygonElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgPolygonElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgPolygonElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgPolygonElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgPolygonElement {}

impl Handle for SvgPolygonElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgPolygonElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGPolygonElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgPolygonElement {
    /// `SVGPolygonElement.points`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "points"))]
    pub fn points(&self) -> SvgPointList {
        match self.absent {}
    }

    /// `SVGPolygonElement.animatedPoints`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animatedPoints"))]
    pub fn animated_points(&self) -> SvgPointList {
        match self.absent {}
    }
}

/// `SVGTextContentElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTextContentElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTextContentElement"))]
pub struct SvgTextContentElement {
    pub(in crate::web::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgTextContentElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgTextContentElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgTextContentElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgTextContentElement {}

impl Handle for SvgTextContentElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgTextContentElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGTextContentElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgTextContentElement {
    /// `SVGTextContentElement.textLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textLength"))]
    pub fn text_length(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGTextContentElement.lengthAdjust`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lengthAdjust"))]
    pub fn length_adjust(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGTextContentElement.getNumberOfChars`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getNumberOfChars"))]
    pub fn get_number_of_chars(&self) -> i32 {
        match self.absent {}
    }

    /// `SVGTextContentElement.getComputedTextLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getComputedTextLength"))]
    pub fn get_computed_text_length(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGTextContentElement.getSubStringLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSubStringLength", throws))]
    pub fn get_sub_string_length(&self, charnum: u32, nchars: u32) -> Result<f32, JsError> {
        let _ = (charnum, nchars);
        match self.absent {}
    }

    /// `SVGTextContentElement.getRotationOfChar`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRotationOfChar", throws))]
    pub fn get_rotation_of_char(&self, charnum: u32) -> Result<f32, JsError> {
        let _ = charnum;
        match self.absent {}
    }

    /// `SVGTextContentElement.getCharNumAtPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCharNumAtPosition"))]
    pub fn get_char_num_at_position(&self) -> i32 {
        match self.absent {}
    }

    /// `SVGTextContentElement.getCharNumAtPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCharNumAtPosition"))]
    pub fn get_char_num_at_position_with_point(&self, point: &DomPointInit) -> i32 {
        let _ = point;
        match self.absent {}
    }

    /// `SVGTextContentElement.selectSubString`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGTextContentElement.selectSubString`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "selectSubString", throws))]
    pub fn select_sub_string(&self, charnum: u32, nchars: u32) -> Result<(), JsError> {
        let _ = (charnum, nchars);
        match self.absent {}
    }
}

impl SvgTextContentElement {
    /// `SVGTextContentElement.LENGTHADJUST_UNKNOWN`.
    pub const LENGTHADJUST_UNKNOWN: u16 = 0;

    /// `SVGTextContentElement.LENGTHADJUST_SPACING`.
    pub const LENGTHADJUST_SPACING: u16 = 1;

    /// `SVGTextContentElement.LENGTHADJUST_SPACINGANDGLYPHS`.
    pub const LENGTHADJUST_SPACINGANDGLYPHS: u16 = 2;
}
