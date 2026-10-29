// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsExpression {
    /// `Foundation.NSExpression.init(forSubquery:usingIteratorVariable:predicate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(forSubquery:usingIteratorVariable:predicate:)")
    )]
    pub fn with_for_subquery_using_iterator_variable_predicate(
        platform: Platform,
        expression: &NsExpression,
        variable: &str,
        predicate: &NsPredicate,
    ) -> NsExpression {
        let _ = (expression, variable, predicate);
        platform.never()
    }

    /// `Foundation.NSExpression.init(forFunction:selectorName:arguments:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(forFunction:selectorName:arguments:)")
    )]
    pub fn with_for_function_selector_name_arguments(
        platform: Platform,
        target: &NsExpression,
        name: &str,
        parameters: Option<&[&NsObject]>,
    ) -> NsExpression {
        let _ = (target, name, parameters);
        platform.never()
    }

    /// `Foundation.NSExpression.expressionForAnyKey()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "expressionForAnyKey()")
    )]
    pub fn expression_for_any_key(platform: Platform) -> NsExpression {
        platform.never()
    }

    /// `Foundation.NSExpression.init(forConditional:trueExpression:falseExpression:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(forConditional:trueExpression:falseExpression:)")
    )]
    pub fn with_for_conditional_true_expression_false_expression(
        platform: Platform,
        predicate: &NsPredicate,
        true_expression: &NsExpression,
        false_expression: &NsExpression,
    ) -> NsExpression {
        let _ = (predicate, true_expression, false_expression);
        platform.never()
    }

    /// `Foundation.NSExpression.init(expressionType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(expressionType:)"))]
    pub fn with_expression_type(
        platform: Platform,
        type_: NsExpressionExpressionType,
    ) -> NsExpression {
        let _ = type_;
        platform.never()
    }

    /// `Foundation.NSExpression.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsExpression> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSExpression.expressionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expressionType"))]
    pub fn expression_type(&self) -> NsExpressionExpressionType {
        match self.absent {}
    }

    /// `Foundation.NSExpression.keyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyPath"))]
    pub fn key_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSExpression.function`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "function"))]
    pub fn function(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSExpression.variable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variable"))]
    pub fn variable(&self) -> String {
        match self.absent {}
    }
}

impl NsExpression {
    /// `Foundation.NSExpression.operand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "operand"))]
    pub fn operand(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments"))]
    pub fn arguments(&self) -> Option<Vec<NsExpression>> {
        match self.absent {}
    }

    /// `Foundation.NSExpression.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate"))]
    pub fn predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// `Foundation.NSExpression.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "left"))]
    pub fn left(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "right"))]
    pub fn right(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.true`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "true"))]
    pub fn true_(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.false`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "false"))]
    pub fn false_(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.allowEvaluation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowEvaluation()"))]
    pub fn allow_evaluation(&self) {
        match self.absent {}
    }

    /// `Foundation.NSExpression.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsExpression {
        platform.never()
    }

    /// `Foundation.NSExpression.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsExpression {
    /// `Foundation.NSExpression.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSExpression.ExpressionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSExpression.ExpressionType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsExpressionExpressionType(pub usize);

impl NsExpressionExpressionType {
    /// `Foundation.NSExpression.ExpressionType.constantValue`.
    pub const CONSTANT_VALUE: NsExpressionExpressionType = NsExpressionExpressionType(0);

    /// `Foundation.NSExpression.ExpressionType.evaluatedObject`.
    pub const EVALUATED_OBJECT: NsExpressionExpressionType = NsExpressionExpressionType(1);

    /// `Foundation.NSExpression.ExpressionType.variable`.
    pub const VARIABLE: NsExpressionExpressionType = NsExpressionExpressionType(2);

    /// `Foundation.NSExpression.ExpressionType.keyPath`.
    pub const KEY_PATH: NsExpressionExpressionType = NsExpressionExpressionType(3);

    /// `Foundation.NSExpression.ExpressionType.function`.
    pub const FUNCTION: NsExpressionExpressionType = NsExpressionExpressionType(4);

    /// `Foundation.NSExpression.ExpressionType.unionSet`.
    pub const UNION_SET: NsExpressionExpressionType = NsExpressionExpressionType(5);

    /// `Foundation.NSExpression.ExpressionType.intersectSet`.
    pub const INTERSECT_SET: NsExpressionExpressionType = NsExpressionExpressionType(6);

    /// `Foundation.NSExpression.ExpressionType.minusSet`.
    pub const MINUS_SET: NsExpressionExpressionType = NsExpressionExpressionType(7);

    /// `Foundation.NSExpression.ExpressionType.subquery`.
    pub const SUBQUERY: NsExpressionExpressionType = NsExpressionExpressionType(13);

    /// `Foundation.NSExpression.ExpressionType.aggregate`.
    pub const AGGREGATE: NsExpressionExpressionType = NsExpressionExpressionType(14);

    /// `Foundation.NSExpression.ExpressionType.anyKey`.
    pub const ANY_KEY: NsExpressionExpressionType = NsExpressionExpressionType(15);

    /// `Foundation.NSExpression.ExpressionType.block`.
    pub const BLOCK: NsExpressionExpressionType = NsExpressionExpressionType(19);

    /// `Foundation.NSExpression.ExpressionType.conditional`.
    pub const CONDITIONAL: NsExpressionExpressionType = NsExpressionExpressionType(20);
}
