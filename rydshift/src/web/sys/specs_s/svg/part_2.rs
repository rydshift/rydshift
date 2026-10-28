// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgLength {
    /// `SVGLength.SVG_LENGTHTYPE_UNKNOWN`.
    pub const SVG_LENGTHTYPE_UNKNOWN: u16 = 0;

    /// `SVGLength.SVG_LENGTHTYPE_NUMBER`.
    pub const SVG_LENGTHTYPE_NUMBER: u16 = 1;

    /// `SVGLength.SVG_LENGTHTYPE_PERCENTAGE`.
    pub const SVG_LENGTHTYPE_PERCENTAGE: u16 = 2;

    /// `SVGLength.SVG_LENGTHTYPE_EMS`.
    pub const SVG_LENGTHTYPE_EMS: u16 = 3;

    /// `SVGLength.SVG_LENGTHTYPE_EXS`.
    pub const SVG_LENGTHTYPE_EXS: u16 = 4;

    /// `SVGLength.SVG_LENGTHTYPE_PX`.
    pub const SVG_LENGTHTYPE_PX: u16 = 5;

    /// `SVGLength.SVG_LENGTHTYPE_CM`.
    pub const SVG_LENGTHTYPE_CM: u16 = 6;

    /// `SVGLength.SVG_LENGTHTYPE_MM`.
    pub const SVG_LENGTHTYPE_MM: u16 = 7;

    /// `SVGLength.SVG_LENGTHTYPE_IN`.
    pub const SVG_LENGTHTYPE_IN: u16 = 8;

    /// `SVGLength.SVG_LENGTHTYPE_PT`.
    pub const SVG_LENGTHTYPE_PT: u16 = 9;

    /// `SVGLength.SVG_LENGTHTYPE_PC`.
    pub const SVG_LENGTHTYPE_PC: u16 = 10;
}

/// `SVGAngle`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAngle).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAngle"))]
pub struct SvgAngle {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAngle {}

impl Handle for SvgAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAngle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAngle {
    /// `SVGAngle.unitType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unitType"))]
    pub fn unit_type(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGAngle.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAngle.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAngle.valueInSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "valueInSpecifiedUnits"))]
    pub fn value_in_specified_units(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAngle.valueInSpecifiedUnits`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "valueInSpecifiedUnits"))]
    pub fn set_value_in_specified_units(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAngle.valueAsString`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "valueAsString"))]
    pub fn value_as_string(&self) -> String {
        match self.absent {}
    }

    /// `SVGAngle.valueAsString`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "valueAsString"))]
    pub fn set_value_as_string(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAngle.newValueSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "newValueSpecifiedUnits", throws)
    )]
    pub fn new_value_specified_units(
        &self,
        unit_type: u16,
        value_in_specified_units: f32,
    ) -> Result<(), JsError> {
        let _ = (unit_type, value_in_specified_units);
        match self.absent {}
    }

    /// `SVGAngle.convertToSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "convertToSpecifiedUnits", throws)
    )]
    pub fn convert_to_specified_units(&self, unit_type: u16) -> Result<(), JsError> {
        let _ = unit_type;
        match self.absent {}
    }
}

impl SvgAngle {
    /// `SVGAngle.SVG_ANGLETYPE_UNKNOWN`.
    pub const SVG_ANGLETYPE_UNKNOWN: u16 = 0;

    /// `SVGAngle.SVG_ANGLETYPE_UNSPECIFIED`.
    pub const SVG_ANGLETYPE_UNSPECIFIED: u16 = 1;

    /// `SVGAngle.SVG_ANGLETYPE_DEG`.
    pub const SVG_ANGLETYPE_DEG: u16 = 2;

    /// `SVGAngle.SVG_ANGLETYPE_RAD`.
    pub const SVG_ANGLETYPE_RAD: u16 = 3;

    /// `SVGAngle.SVG_ANGLETYPE_GRAD`.
    pub const SVG_ANGLETYPE_GRAD: u16 = 4;
}

/// `SVGNumberList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGNumberList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGNumberList"))]
pub struct SvgNumberList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgNumberList {}

impl Handle for SvgNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGNumberList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
