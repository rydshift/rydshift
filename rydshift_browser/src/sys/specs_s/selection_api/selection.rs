// What `selection-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Selection`: [MDN](https://developer.mozilla.org/docs/Web/API/Selection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Selection"))]
pub struct Selection {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Selection {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Selection {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Selection {}

impl Handle for Selection {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Selection {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Selection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Selection {
    /// `Selection.anchorNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "anchorNode"))]
    pub fn anchor_node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Selection.anchorOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "anchorOffset"))]
    pub fn anchor_offset(&self) -> u32 {
        match self.absent {}
    }

    /// `Selection.focusNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "focusNode"))]
    pub fn focus_node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Selection.focusOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "focusOffset"))]
    pub fn focus_offset(&self) -> u32 {
        match self.absent {}
    }

    /// `Selection.isCollapsed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "isCollapsed"))]
    pub fn is_collapsed(&self) -> bool {
        match self.absent {}
    }

    /// `Selection.rangeCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rangeCount"))]
    pub fn range_count(&self) -> u32 {
        match self.absent {}
    }

    /// `Selection.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `Selection.direction`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.direction`).
    #[cfg_attr(rydshift, rydshift::host(getter = "direction"))]
    pub fn direction(&self, feature: crate::features::SelectionDirection) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Selection.getRangeAt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getRangeAt", throws))]
    pub fn get_range_at(&self, index: u32) -> Result<Range, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `Selection.addRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "addRange"))]
    pub fn add_range(&self, range: &Range) {
        let _ = range;
        match self.absent {}
    }
}

impl Selection {
    /// `Selection.removeRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeRange", throws))]
    pub fn remove_range(&self, range: &Range) -> Result<(), JsError> {
        let _ = range;
        match self.absent {}
    }

    /// `Selection.removeAllRanges`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeAllRanges", throws))]
    pub fn remove_all_ranges(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Selection.empty`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "empty", throws))]
    pub fn empty(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Selection.getComposedRanges`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.getComposedRanges`).
    #[cfg_attr(rydshift, rydshift::host(method = "getComposedRanges"))]
    pub fn get_composed_ranges(
        &self,
        feature: crate::features::SelectionGetComposedRanges,
    ) -> Vec<StaticRange> {
        let _ = feature;
        match self.absent {}
    }

    /// `Selection.getComposedRanges`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.getComposedRanges`).
    #[cfg_attr(rydshift, rydshift::host(method = "getComposedRanges"))]
    pub fn get_composed_ranges_with_options(
        &self,
        feature: crate::features::SelectionGetComposedRanges,
        options: &GetComposedRangesOptions,
    ) -> Vec<StaticRange> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Selection.collapse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "collapse", throws))]
    pub fn collapse(&self, node: Option<&Node>) -> Result<(), SelectionCollapseError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.collapse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "collapse", throws))]
    pub fn collapse_with_offset(
        &self,
        node: Option<&Node>,
        offset: u32,
    ) -> Result<(), SelectionCollapseError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Selection.setPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setPosition", throws))]
    pub fn set_position(&self, node: Option<&Node>) -> Result<(), JsError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.setPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setPosition", throws))]
    pub fn set_position_with_offset(
        &self,
        node: Option<&Node>,
        offset: u32,
    ) -> Result<(), JsError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Selection.collapseToStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "collapseToStart", throws))]
    pub fn collapse_to_start(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}
