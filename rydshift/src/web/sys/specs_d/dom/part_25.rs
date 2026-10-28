// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XPathEvaluator {
    /// `new XPathEvaluator(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XPathEvaluator"))]
    pub fn new(scope: &Window) -> XPathEvaluator {
        match scope.absent {}
    }

    /// `XPathEvaluator.createExpression`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createExpression"))]
    pub fn create_expression(&self, expression: &str) -> XPathExpression {
        let _ = expression;
        match self.absent {}
    }

    /// `XPathEvaluator.createExpression`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createExpression"))]
    pub fn create_expression_with_resolver(
        &self,
        expression: &str,
        resolver: Option<&JsFunction>,
    ) -> XPathExpression {
        let _ = (expression, resolver);
        match self.absent {}
    }

    /// `XPathEvaluator.createNSResolver`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XPathEvaluator.createNSResolver`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createNSResolver"))]
    pub fn create_ns_resolver(&self, node_resolver: &Node) -> Node {
        let _ = node_resolver;
        match self.absent {}
    }

    /// `XPathEvaluator.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate"))]
    pub fn evaluate(&self, expression: &str, context_node: &Node) -> XPathResult {
        let _ = (expression, context_node);
        match self.absent {}
    }

    /// `XPathEvaluator.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate"))]
    pub fn evaluate_with_resolver(
        &self,
        expression: &str,
        context_node: &Node,
        resolver: Option<&JsFunction>,
    ) -> XPathResult {
        let _ = (expression, context_node, resolver);
        match self.absent {}
    }

    /// `XPathEvaluator.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate"))]
    pub fn evaluate_with_resolver_and_type(
        &self,
        expression: &str,
        context_node: &Node,
        resolver: Option<&JsFunction>,
        type_: u16,
    ) -> XPathResult {
        let _ = (expression, context_node, resolver, type_);
        match self.absent {}
    }

    /// `XPathEvaluator.evaluate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "evaluate"))]
    pub fn evaluate_with_resolver_and_type_and_result(
        &self,
        expression: &str,
        context_node: &Node,
        resolver: Option<&JsFunction>,
        type_: u16,
        result: Option<&XPathResult>,
    ) -> XPathResult {
        let _ = (expression, context_node, resolver, type_, result);
        match self.absent {}
    }
}

/// `XSLTProcessor`: [MDN](https://developer.mozilla.org/docs/Web/API/XSLTProcessor).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XSLTProcessor"))]
pub struct XsltProcessor {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XsltProcessor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XsltProcessor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XsltProcessor {}

impl Handle for XsltProcessor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XsltProcessor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XSLTProcessor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
