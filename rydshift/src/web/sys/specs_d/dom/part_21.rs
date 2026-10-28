// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Range {
    /// `new Range(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Range", throws))]
    pub fn new(scope: &Window) -> Result<Range, JsError> {
        match scope.absent {}
    }

    /// `Range.commonAncestorContainer`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "commonAncestorContainer", throws)
    )]
    pub fn common_ancestor_container(&self) -> Result<Node, JsError> {
        match self.absent {}
    }

    /// `Range.setStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStart", throws))]
    pub fn set_start(&self, node: &Node, offset: u32) -> Result<(), JsError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Range.setEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setEnd", throws))]
    pub fn set_end(&self, node: &Node, offset: u32) -> Result<(), JsError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Range.setStartBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStartBefore", throws))]
    pub fn set_start_before(&self, node: &Node) -> Result<(), RangeSetStartBeforeError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.setStartAfter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStartAfter", throws))]
    pub fn set_start_after(&self, node: &Node) -> Result<(), RangeSetStartAfterError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.setEndBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setEndBefore", throws))]
    pub fn set_end_before(&self, node: &Node) -> Result<(), RangeSetEndBeforeError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.setEndAfter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setEndAfter", throws))]
    pub fn set_end_after(&self, node: &Node) -> Result<(), RangeSetEndAfterError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.collapse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "collapse"))]
    pub fn collapse(&self) {
        match self.absent {}
    }

    /// `Range.collapse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "collapse"))]
    pub fn collapse_with_to_start(&self, to_start: bool) {
        let _ = to_start;
        match self.absent {}
    }
}

impl Range {
    /// `Range.selectNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "selectNode", throws))]
    pub fn select_node(&self, node: &Node) -> Result<(), JsError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.selectNodeContents`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "selectNodeContents", throws))]
    pub fn select_node_contents(&self, node: &Node) -> Result<(), InvalidNodeTypeError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.compareBoundaryPoints`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compareBoundaryPoints", throws))]
    pub fn compare_boundary_points(
        &self,
        how: u16,
        source_range: &Range,
    ) -> Result<i16, RangeCompareBoundaryPointsError> {
        let _ = (how, source_range);
        match self.absent {}
    }

    /// `Range.deleteContents`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteContents", throws))]
    pub fn delete_contents(&self) -> Result<(), IndexSizeError> {
        match self.absent {}
    }

    /// `Range.extractContents`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "extractContents", throws))]
    pub fn extract_contents(&self) -> Result<DocumentFragment, JsError> {
        match self.absent {}
    }

    /// `Range.cloneContents`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cloneContents", throws))]
    pub fn clone_contents(&self) -> Result<DocumentFragment, JsError> {
        match self.absent {}
    }

    /// `Range.insertNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertNode", throws))]
    pub fn insert_node(&self, node: &Node) -> Result<(), JsError> {
        let _ = node;
        match self.absent {}
    }

    /// `Range.surroundContents`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "surroundContents", throws))]
    pub fn surround_contents(&self, new_parent: &Node) -> Result<(), RangeSurroundContentsError> {
        let _ = new_parent;
        match self.absent {}
    }

    /// `Range.cloneRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cloneRange"))]
    pub fn clone_range(&self) -> Range {
        match self.absent {}
    }

    /// `Range.detach`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Range.detach`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "detach"))]
    pub fn detach(&self) {
        match self.absent {}
    }
}

impl Range {
    /// `Range.isPointInRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInRange", throws))]
    pub fn is_point_in_range(
        &self,
        node: &Node,
        offset: u32,
    ) -> Result<bool, RangeIsPointInRangeError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Range.comparePoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "comparePoint", throws))]
    pub fn compare_point(&self, node: &Node, offset: u32) -> Result<i16, RangeComparePointError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Range.intersectsNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "intersectsNode"))]
    pub fn intersects_node(&self, node: &Node) -> bool {
        let _ = node;
        match self.absent {}
    }
}

impl Range {
    /// `Range.START_TO_START`.
    pub const START_TO_START: u16 = 0;

    /// `Range.START_TO_END`.
    pub const START_TO_END: u16 = 1;

    /// `Range.END_TO_END`.
    pub const END_TO_END: u16 = 2;

    /// `Range.END_TO_START`.
    pub const END_TO_START: u16 = 3;
}
