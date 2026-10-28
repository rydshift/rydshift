// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgNumberList {
    /// `SVGNumberList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGNumberList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGNumberList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGNumberList.initialize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initialize", throws))]
    pub fn initialize(&self, new_item: &SvgNumber) -> Result<SvgNumber, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGNumberList.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getItem", throws))]
    pub fn get_item(&self, index: u32) -> Result<SvgNumber, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGNumberList.insertItemBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertItemBefore", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceItem", throws))]
    pub fn replace_item(&self, new_item: &SvgNumber, index: u32) -> Result<SvgNumber, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGNumberList.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeItem", throws))]
    pub fn remove_item(&self, index: u32) -> Result<SvgNumber, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGNumberList.appendItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendItem", throws))]
    pub fn append_item(&self, new_item: &SvgNumber) -> Result<SvgNumber, JsError> {
        let _ = new_item;
        match self.absent {}
    }
}

/// `SVGLengthList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGLengthList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGLengthList"))]
pub struct SvgLengthList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgLengthList {}

impl Handle for SvgLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGLengthList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgLengthList {
    /// `SVGLengthList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGLengthList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGLengthList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGLengthList.initialize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initialize", throws))]
    pub fn initialize(&self, new_item: &SvgLength) -> Result<SvgLength, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGLengthList.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getItem", throws))]
    pub fn get_item(&self, index: u32) -> Result<SvgLength, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGLengthList.insertItemBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertItemBefore", throws))]
    pub fn insert_item_before(
        &self,
        new_item: &SvgLength,
        index: u32,
    ) -> Result<SvgLength, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGLengthList.replaceItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceItem", throws))]
    pub fn replace_item(&self, new_item: &SvgLength, index: u32) -> Result<SvgLength, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGLengthList.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeItem", throws))]
    pub fn remove_item(&self, index: u32) -> Result<SvgLength, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGLengthList.appendItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendItem", throws))]
    pub fn append_item(&self, new_item: &SvgLength) -> Result<SvgLength, JsError> {
        let _ = new_item;
        match self.absent {}
    }
}
