// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgAngle {
    /// `SVGAngle.unitType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "unitType"))]
    pub fn unit_type(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGAngle.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAngle.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAngle.valueInSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "valueInSpecifiedUnits"))]
    pub fn value_in_specified_units(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAngle.valueInSpecifiedUnits`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "valueInSpecifiedUnits"))]
    pub fn set_value_in_specified_units(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAngle.valueAsString`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "valueAsString"))]
    pub fn value_as_string(&self) -> String {
        match self.absent {}
    }

    /// `SVGAngle.valueAsString`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "valueAsString"))]
    pub fn set_value_as_string(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAngle.newValueSpecifiedUnits`.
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

    /// `SVGAngle.convertToSpecifiedUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "convertToSpecifiedUnits", throws))]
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
#[cfg_attr(rydshift, rydshift::host(interface = "SVGNumberList"))]
pub struct SvgNumberList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgNumberList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgNumberList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgNumberList {}

impl Handle for SvgNumberList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgNumberList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGNumberList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgNumberList {
    /// `SVGNumberList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGNumberList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGNumberList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGNumberList.initialize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "initialize", throws))]
    pub fn initialize(&self, new_item: &SvgNumber) -> Result<SvgNumber, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGNumberList.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getItem", throws))]
    pub fn get_item(&self, index: u32) -> Result<SvgNumber, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGNumberList.insertItemBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "insertItemBefore", throws))]
    pub fn insert_item_before(
        &self,
        new_item: &SvgNumber,
        index: u32,
    ) -> Result<SvgNumber, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGNumberList.replaceItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "replaceItem", throws))]
    pub fn replace_item(&self, new_item: &SvgNumber, index: u32) -> Result<SvgNumber, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGNumberList.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeItem", throws))]
    pub fn remove_item(&self, index: u32) -> Result<SvgNumber, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGNumberList.appendItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "appendItem", throws))]
    pub fn append_item(&self, new_item: &SvgNumber) -> Result<SvgNumber, JsError> {
        let _ = new_item;
        match self.absent {}
    }
}
