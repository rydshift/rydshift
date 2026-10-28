// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgTransformList {
    /// `SVGTransformList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGTransformList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGTransformList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGTransformList.initialize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initialize", throws))]
    pub fn initialize(&self, new_item: &SvgTransform) -> Result<SvgTransform, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGTransformList.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getItem", throws))]
    pub fn get_item(&self, index: u32) -> Result<SvgTransform, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGTransformList.insertItemBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertItemBefore", throws))]
    pub fn insert_item_before(
        &self,
        new_item: &SvgTransform,
        index: u32,
    ) -> Result<SvgTransform, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGTransformList.replaceItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceItem", throws))]
    pub fn replace_item(
        &self,
        new_item: &SvgTransform,
        index: u32,
    ) -> Result<SvgTransform, JsError> {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `SVGTransformList.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeItem", throws))]
    pub fn remove_item(&self, index: u32) -> Result<SvgTransform, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SVGTransformList.appendItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendItem", throws))]
    pub fn append_item(&self, new_item: &SvgTransform) -> Result<SvgTransform, JsError> {
        let _ = new_item;
        match self.absent {}
    }

    /// `SVGTransformList.createSVGTransformFromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGTransformFromMatrix"))]
    pub fn create_svg_transform_from_matrix(&self) -> SvgTransform {
        match self.absent {}
    }
}

impl SvgTransformList {
    /// `SVGTransformList.createSVGTransformFromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSVGTransformFromMatrix"))]
    pub fn create_svg_transform_from_matrix_with_matrix(
        &self,
        matrix: &DomMatrix2DInit,
    ) -> SvgTransform {
        let _ = matrix;
        match self.absent {}
    }

    /// `SVGTransformList.consolidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "consolidate", throws))]
    pub fn consolidate(&self) -> Result<Option<SvgTransform>, JsError> {
        match self.absent {}
    }
}

/// `SVGAnimatedTransformList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedTransformList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedTransformList"))]
pub struct SvgAnimatedTransformList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedTransformList {}

impl Handle for SvgAnimatedTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedTransformList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedTransformList {
    /// `SVGAnimatedTransformList.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> SvgTransformList {
        match self.absent {}
    }

    /// `SVGAnimatedTransformList.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> SvgTransformList {
        match self.absent {}
    }
}

/// `SVGPreserveAspectRatio`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGPreserveAspectRatio).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGPreserveAspectRatio"))]
pub struct SvgPreserveAspectRatio {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgPreserveAspectRatio {}

impl Handle for SvgPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGPreserveAspectRatio"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
