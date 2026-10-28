// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XPathResult {
    /// `XPathResult.resultType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "resultType"))]
    pub fn result_type(&self) -> u16 {
        match self.absent {}
    }

    /// `XPathResult.numberValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberValue", throws))]
    pub fn number_value(&self) -> Result<f64, JsError> {
        match self.absent {}
    }

    /// `XPathResult.stringValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stringValue", throws))]
    pub fn string_value(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `XPathResult.booleanValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "booleanValue", throws))]
    pub fn boolean_value(&self) -> Result<bool, JsError> {
        match self.absent {}
    }

    /// `XPathResult.singleNodeValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "singleNodeValue", throws))]
    pub fn single_node_value(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `XPathResult.invalidIteratorState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "invalidIteratorState"))]
    pub fn invalid_iterator_state(&self) -> bool {
        match self.absent {}
    }

    /// `XPathResult.snapshotLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "snapshotLength", throws))]
    pub fn snapshot_length(&self) -> Result<u32, JsError> {
        match self.absent {}
    }

    /// `XPathResult.iterateNext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "iterateNext", throws))]
    pub fn iterate_next(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `XPathResult.snapshotItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "snapshotItem", throws))]
    pub fn snapshot_item(&self, index: u32) -> Result<Option<Node>, JsError> {
        let _ = index;
        match self.absent {}
    }
}

impl XPathResult {
    /// `XPathResult.ANY_TYPE`.
    pub const ANY_TYPE: u16 = 0;

    /// `XPathResult.NUMBER_TYPE`.
    pub const NUMBER_TYPE: u16 = 1;

    /// `XPathResult.STRING_TYPE`.
    pub const STRING_TYPE: u16 = 2;

    /// `XPathResult.BOOLEAN_TYPE`.
    pub const BOOLEAN_TYPE: u16 = 3;

    /// `XPathResult.UNORDERED_NODE_ITERATOR_TYPE`.
    pub const UNORDERED_NODE_ITERATOR_TYPE: u16 = 4;

    /// `XPathResult.ORDERED_NODE_ITERATOR_TYPE`.
    pub const ORDERED_NODE_ITERATOR_TYPE: u16 = 5;

    /// `XPathResult.UNORDERED_NODE_SNAPSHOT_TYPE`.
    pub const UNORDERED_NODE_SNAPSHOT_TYPE: u16 = 6;

    /// `XPathResult.ORDERED_NODE_SNAPSHOT_TYPE`.
    pub const ORDERED_NODE_SNAPSHOT_TYPE: u16 = 7;

    /// `XPathResult.ANY_UNORDERED_NODE_TYPE`.
    pub const ANY_UNORDERED_NODE_TYPE: u16 = 8;

    /// `XPathResult.FIRST_ORDERED_NODE_TYPE`.
    pub const FIRST_ORDERED_NODE_TYPE: u16 = 9;
}

/// `XPathExpression`: [MDN](https://developer.mozilla.org/docs/Web/API/XPathExpression).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XPathExpression"))]
pub struct XPathExpression {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XPathExpression {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XPathExpression {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XPathExpression {}

impl Handle for XPathExpression {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XPathExpression {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XPathExpression"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XPathExpression {
    /// `XPathExpression.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate(&self, context_node: &Node) -> Result<XPathResult, JsError> {
        let _ = context_node;
        match self.absent {}
    }

    /// `XPathExpression.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate_with_type(
        &self,
        context_node: &Node,
        type_: u16,
    ) -> Result<XPathResult, JsError> {
        let _ = (context_node, type_);
        match self.absent {}
    }

    /// `XPathExpression.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate_with_type_and_result(
        &self,
        context_node: &Node,
        type_: u16,
        result: Option<&XPathResult>,
    ) -> Result<XPathResult, JsError> {
        let _ = (context_node, type_, result);
        match self.absent {}
    }
}

/// `XPathEvaluator`: [MDN](https://developer.mozilla.org/docs/Web/API/XPathEvaluator).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XPathEvaluator"))]
pub struct XPathEvaluator {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XPathEvaluator {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XPathEvaluator {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XPathEvaluator {}

impl Handle for XPathEvaluator {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XPathEvaluator {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XPathEvaluator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
