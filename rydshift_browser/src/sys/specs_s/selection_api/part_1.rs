// What `selection-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Selection {
    /// `Selection.collapseToEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "collapseToEnd", throws))]
    pub fn collapse_to_end(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Selection.extend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "extend", throws))]
    pub fn extend(&self, node: &Node) -> Result<(), SelectionExtendError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.extend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "extend", throws))]
    pub fn extend_with_offset(&self, node: &Node, offset: u32) -> Result<(), SelectionExtendError> {
        let _ = (node, offset);
        match self.absent {}
    }

    /// `Selection.setBaseAndExtent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setBaseAndExtent", throws))]
    pub fn set_base_and_extent(
        &self,
        anchor_node: &Node,
        anchor_offset: u32,
        focus_node: &Node,
        focus_offset: u32,
    ) -> Result<(), SelectionSetBaseAndExtentError> {
        let _ = (anchor_node, anchor_offset, focus_node, focus_offset);
        match self.absent {}
    }

    /// `Selection.selectAllChildren`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "selectAllChildren", throws))]
    pub fn select_all_children(&self, node: &Node) -> Result<(), InvalidNodeTypeError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.modify`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "modify"))]
    pub fn modify(&self) {
        match self.absent {}
    }

    /// `Selection.modify`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "modify"))]
    pub fn modify_with_alter(&self, alter: &str) {
        let _ = alter;
        match self.absent {}
    }

    /// `Selection.modify`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "modify"))]
    pub fn modify_with_alter_and_direction(&self, alter: &str, direction: &str) {
        let _ = (alter, direction);
        match self.absent {}
    }

    /// `Selection.modify`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "modify"))]
    pub fn modify_with_alter_and_direction_and_granularity(
        &self,
        alter: &str,
        direction: &str,
        granularity: &str,
    ) {
        let _ = (alter, direction, granularity);
        match self.absent {}
    }

    /// `Selection.deleteFromDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteFromDocument", throws))]
    pub fn delete_from_document(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl Selection {
    /// `Selection.containsNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "containsNode", throws))]
    pub fn contains_node(&self, node: &Node) -> Result<bool, JsError> {
        let _ = node;
        match self.absent {}
    }

    /// `Selection.containsNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "containsNode", throws))]
    pub fn contains_node_with_allow_partial_containment(
        &self,
        node: &Node,
        allow_partial_containment: bool,
    ) -> Result<bool, JsError> {
        let _ = (node, allow_partial_containment);
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.onselectstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectstart"))]
    pub fn onselectstart(&self, feature: crate::features::SvgElementOnselectstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onselectstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectstart"))]
    pub fn set_onselectstart(
        &self,
        feature: crate::features::SvgElementOnselectstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Document {
    /// `Document.getSelection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSelection", throws))]
    pub fn get_selection(&self) -> Result<Option<Selection>, JsError> {
        match self.absent {}
    }

    /// `Document.onselectstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectstart"))]
    pub fn onselectstart(&self, feature: crate::features::DocumentOnselectstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onselectstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectstart"))]
    pub fn set_onselectstart(
        &self,
        feature: crate::features::DocumentOnselectstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onselectionchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectionchange"))]
    pub fn onselectionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onselectionchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectionchange"))]
    pub fn set_onselectionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
