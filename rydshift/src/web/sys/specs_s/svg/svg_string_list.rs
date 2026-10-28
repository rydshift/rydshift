// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGStringList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGStringList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGStringList"))]
pub struct SvgStringList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgStringList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgStringList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgStringList {}

impl Handle for SvgStringList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgStringList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGStringList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgStringList {
    /// `SVGStringList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGStringList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGStringList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }

    /// `SVGStringList.initialize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initialize", throws))]
    pub fn initialize(&self, new_item: &str) -> Result<String, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGStringList.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getItem", throws))]
    pub fn get_item(&self, index: u32) -> Result<String, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGStringList.insertItemBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertItemBefore", throws))]
    pub fn insert_item_before(&self, new_item: &str, index: u32) -> Result<String, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGStringList.replaceItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceItem", throws))]
    pub fn replace_item(&self, new_item: &str, index: u32) -> Result<String, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGStringList.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeItem", throws))]
    pub fn remove_item(&self, index: u32) -> Result<String, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGStringList.appendItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendItem", throws))]
    pub fn append_item(&self, new_item: &str) -> Result<String, JsError> {
        let _ = new_item;
        match self.absent {}
    }
}

/// `SVGAnimatedBoolean`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedBoolean).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedBoolean"))]
pub struct SvgAnimatedBoolean {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedBoolean {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedBoolean {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedBoolean {}

impl Handle for SvgAnimatedBoolean {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedBoolean {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedBoolean"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedBoolean {
    /// `SVGAnimatedBoolean.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> bool {
        match self.absent {}
    }

    /// `SVGAnimatedBoolean.baseVal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "baseVal"))]
    pub fn set_base_val(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAnimatedBoolean.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> bool {
        match self.absent {}
    }
}

/// `SVGAnimatedEnumeration`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedEnumeration).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedEnumeration"))]
pub struct SvgAnimatedEnumeration {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedEnumeration {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedEnumeration {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedEnumeration {}

impl Handle for SvgAnimatedEnumeration {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedEnumeration {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedEnumeration"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
