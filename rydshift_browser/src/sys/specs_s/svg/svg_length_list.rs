// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGLengthList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGLengthList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGLengthList"))]
pub struct SvgLengthList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgLengthList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgLengthList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgLengthList {}

impl Handle for SvgLengthList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgLengthList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGLengthList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgLengthList {
    /// `SVGLengthList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGLengthList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGLengthList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGLengthList.initialize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "initialize", throws))]
    pub fn initialize(&self, new_item: &SvgLength) -> Result<SvgLength, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGLengthList.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getItem", throws))]
    pub fn get_item(&self, index: u32) -> Result<SvgLength, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGLengthList.insertItemBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "insertItemBefore", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "replaceItem", throws))]
    pub fn replace_item(&self, new_item: &SvgLength, index: u32) -> Result<SvgLength, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGLengthList.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeItem", throws))]
    pub fn remove_item(&self, index: u32) -> Result<SvgLength, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGLengthList.appendItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "appendItem", throws))]
    pub fn append_item(&self, new_item: &SvgLength) -> Result<SvgLength, JsError> {
        let _ = new_item;
        match self.absent {}
    }
}

/// `SVGStringList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGStringList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGStringList"))]
pub struct SvgStringList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgStringList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgStringList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgStringList {}

impl Handle for SvgStringList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgStringList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGStringList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
