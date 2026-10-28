// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.prepend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prepend", throws, variadic))]
    pub fn prepend(&self, nodes: &[NodeOrString]) -> Result<(), DocumentPrependError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Document.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws, variadic))]
    pub fn append(&self, nodes: &[NodeOrString]) -> Result<(), DocumentAppendError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Document.replaceChildren`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "replaceChildren", throws, variadic)
    )]
    pub fn replace_children(
        &self,
        nodes: &[NodeOrString],
    ) -> Result<(), DocumentReplaceChildrenError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Document.moveBefore`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.moveBefore`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveBefore", throws))]
    pub fn move_before(
        &self,
        feature: crate::web::sys::features::DocumentMoveBefore,
        node: &Node,
        child: Option<&Node>,
    ) -> Result<(), DocumentMoveBeforeError> {
        let _ = (feature, node, child);
        match self.absent {}
    }

    /// `Document.querySelector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "querySelector", throws))]
    pub fn query_selector(&self, selectors: &str) -> Result<Option<Element>, JsError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `Document.querySelectorAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "querySelectorAll", throws))]
    pub fn query_selector_all(&self, selectors: &str) -> Result<NodeList, JsError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `Document.createExpression`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createExpression", throws))]
    pub fn create_expression(&self, expression: &str) -> Result<XPathExpression, JsError> {
        let _ = expression;
        match self.absent {}
    }

    /// `Document.createExpression`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createExpression", throws))]
    pub fn create_expression_with_resolver(
        &self,
        expression: &str,
        resolver: Option<&JsFunction>,
    ) -> Result<XPathExpression, JsError> {
        let _ = (expression, resolver);
        match self.absent {}
    }

    /// `Document.createNSResolver`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.createNSResolver`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createNSResolver"))]
    pub fn create_ns_resolver(
        &self,
        feature: crate::web::sys::features::DocumentCreateNsResolver,
        node_resolver: &Node,
    ) -> Node {
        let _ = (feature, node_resolver);
        match self.absent {}
    }

    /// `Document.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate(&self, expression: &str, context_node: &Node) -> Result<XPathResult, JsError> {
        let _ = (expression, context_node);
        match self.absent {}
    }
}

impl Document {
    /// `Document.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate_with_resolver(
        &self,
        expression: &str,
        context_node: &Node,
        resolver: Option<&JsFunction>,
    ) -> Result<XPathResult, JsError> {
        let _ = (expression, context_node, resolver);
        match self.absent {}
    }

    /// `Document.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate_with_resolver_and_type(
        &self,
        expression: &str,
        context_node: &Node,
        resolver: Option<&JsFunction>,
        type_: u16,
    ) -> Result<XPathResult, JsError> {
        let _ = (expression, context_node, resolver, type_);
        match self.absent {}
    }

    /// `Document.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate", throws))]
    pub fn evaluate_with_resolver_and_type_and_result(
        &self,
        expression: &str,
        context_node: &Node,
        resolver: Option<&JsFunction>,
        type_: u16,
        result: Option<&XPathResult>,
    ) -> Result<XPathResult, JsError> {
        let _ = (expression, context_node, resolver, type_, result);
        match self.absent {}
    }
}

/// `XMLDocument`: [MDN](https://developer.mozilla.org/docs/Web/API/XMLDocument).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XMLDocument"))]
pub struct XmlDocument {
    pub(in crate::web::sys) parent: Document,
}

impl std::ops::Deref for XmlDocument {
    type Target = Document;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Document {
        &self.parent
    }
}

impl Clone for XmlDocument {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XmlDocument {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XmlDocument {}

impl Handle for XmlDocument {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XmlDocument {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XMLDocument"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
