// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgGeometryElement {
    /// `SVGGeometryElement.pathLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pathLength"))]
    pub fn path_length(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInFill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInFill"))]
    pub fn is_point_in_fill(&self) -> bool {
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInFill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInFill"))]
    pub fn is_point_in_fill_with_point(&self, point: &DomPointInit) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInStroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInStroke"))]
    pub fn is_point_in_stroke(&self) -> bool {
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInStroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInStroke"))]
    pub fn is_point_in_stroke_with_point(&self, point: &DomPointInit) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `SVGGeometryElement.getTotalLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getTotalLength"))]
    pub fn get_total_length(&self) -> f32 {
        match self.absent {}
    }
}

/// `SVGNumber`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGNumber).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGNumber"))]
pub struct SvgNumber {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgNumber {}

impl Handle for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGNumber"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgNumber {
    /// `SVGNumber.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGNumber.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}

/// `SVGLength`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGLength).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGLength"))]
pub struct SvgLength {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgLength {}

impl Handle for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGLength"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgLength {
    /// `SVGLength.unitType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "unitType"))]
    pub fn unit_type(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGLength.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value", throws))]
    pub fn value(&self) -> Result<f32, JsError> {
        match self.absent {}
    }

    /// `SVGLength.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value", throws))]
    pub fn set_value(&self, value: f32) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `SVGLength.valueInSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "valueInSpecifiedUnits"))]
    pub fn value_in_specified_units(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGLength.valueInSpecifiedUnits`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "valueInSpecifiedUnits"))]
    pub fn set_value_in_specified_units(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGLength.valueAsString`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "valueAsString"))]
    pub fn value_as_string(&self) -> String {
        match self.absent {}
    }

    /// `SVGLength.valueAsString`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "valueAsString"))]
    pub fn set_value_as_string(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGLength.newValueSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "newValueSpecifiedUnits", throws))]
    pub fn new_value_specified_units(
        &self,
        unit_type: u16,
        value_in_specified_units: f32,
    ) -> Result<(), JsError> {
        let _ = (unit_type, value_in_specified_units);
        match self.absent {}
    }

    /// `SVGLength.convertToSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "convertToSpecifiedUnits", throws))]
    pub fn convert_to_specified_units(&self, unit_type: u16) -> Result<(), JsError> {
        let _ = unit_type;
        match self.absent {}
    }
}
