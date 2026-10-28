// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSExtensionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSExtensionContext")
)]
pub struct NsExtensionContext {
    pub(crate) absent: Absent,
}

impl Clone for NsExtensionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExtensionContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExtensionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExtensionContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExtensionContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExtensionContext {
    /// `Foundation.NSExtensionContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsExtensionContext {
        platform.never()
    }
}

/// `Foundation.NSExtensionItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSExtensionItem"))]
pub struct NsExtensionItem {
    pub(crate) absent: Absent,
}

impl Clone for NsExtensionItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExtensionItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExtensionItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExtensionItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExtensionItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
