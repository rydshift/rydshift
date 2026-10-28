// What `selection-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Selection {
    /// `Selection.anchorNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "anchorNode"))]
    pub fn anchor_node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Selection.anchorOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "anchorOffset"))]
    pub fn anchor_offset(&self) -> u32 {
        match self.absent {}
    }

    /// `Selection.focusNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "focusNode"))]
    pub fn focus_node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Selection.focusOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "focusOffset"))]
    pub fn focus_offset(&self) -> u32 {
        match self.absent {}
    }

    /// `Selection.isCollapsed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isCollapsed"))]
    pub fn is_collapsed(&self) -> bool {
        match self.absent {}
    }

    /// `Selection.rangeCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeCount"))]
    pub fn range_count(&self) -> u32 {
        match self.absent {}
    }

    /// `Selection.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `Selection.direction`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.direction`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self, feature: crate::web::sys::features::SelectionDirection) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Selection.getRangeAt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRangeAt", throws))]
    pub fn get_range_at(&self, index: u32) -> Result<Range, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `Selection.addRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addRange"))]
    pub fn add_range(&self, range: &Range) {
        let _ = range;
        match self.absent {}
    }
}

impl Selection {
    /// `Selection.removeRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeRange", throws))]
    pub fn remove_range(&self, range: &Range) -> Result<(), JsError> {
        let _ = range;
        match self.absent {}
    }

    /// `Selection.removeAllRanges`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeAllRanges", throws))]
    pub fn remove_all_ranges(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Selection.empty`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "empty", throws))]
    pub fn empty(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Selection.getComposedRanges`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.getComposedRanges`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getComposedRanges"))]
    pub fn get_composed_ranges(
        &self,
        feature: crate::web::sys::features::SelectionGetComposedRanges,
    ) -> Vec<StaticRange> {
        let _ = feature;
        match self.absent {}
    }

    /// `Selection.getComposedRanges`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.getComposedRanges`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getComposedRanges"))]
    pub fn get_composed_ranges_with_options(
        &self,
        feature: crate::web::sys::features::SelectionGetComposedRanges,
        options: &GetComposedRangesOptions,
    ) -> Vec<StaticRange> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Selection.collapse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "collapse", throws))]
    pub fn collapse(&self, node: Option<&Node>) -> Result<(), SelectionCollapseError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.collapse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "collapse", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPosition", throws))]
    pub fn set_position(&self, node: Option<&Node>) -> Result<(), JsError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.setPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPosition", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "collapseToStart", throws))]
    pub fn collapse_to_start(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}
