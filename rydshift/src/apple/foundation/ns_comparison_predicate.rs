// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSComparisonPredicate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSComparisonPredicate")
)]
pub struct NsComparisonPredicate {
    absent: Absent,
}

impl Clone for NsComparisonPredicate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsComparisonPredicate {
    /// The value as a `Foundation.NSPredicate`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSComparisonPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsComparisonPredicate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsComparisonPredicate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsComparisonPredicate {
    /// `Foundation.NSComparisonPredicate.init(leftExpression:rightExpression:modifier:type:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(leftExpression:rightExpression:modifier:type:options:)")
    )]
    pub fn with_left_expression_right_expression_modifier_type_options(
        platform: Platform,
        lhs: &NsExpression,
        rhs: &NsExpression,
        modifier: NsComparisonPredicateModifier,
        type_: NsComparisonPredicateOperator,
        options: NsComparisonPredicateOptions,
    ) -> NsComparisonPredicate {
        let _ = (lhs, rhs, modifier, type_, options);
        platform.never()
    }

    /// `Foundation.NSComparisonPredicate.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsComparisonPredicate> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSComparisonPredicate.predicateOperatorType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicateOperatorType"))]
    pub fn predicate_operator_type(&self) -> NsComparisonPredicateOperator {
        match self.absent {}
    }

    /// `Foundation.NSComparisonPredicate.comparisonPredicateModifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "comparisonPredicateModifier")
    )]
    pub fn comparison_predicate_modifier(&self) -> NsComparisonPredicateModifier {
        match self.absent {}
    }

    /// `Foundation.NSComparisonPredicate.leftExpression`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftExpression"))]
    pub fn left_expression(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSComparisonPredicate.rightExpression`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightExpression"))]
    pub fn right_expression(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSComparisonPredicate.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> NsComparisonPredicateOptions {
        match self.absent {}
    }

    /// `Foundation.NSComparisonPredicate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsComparisonPredicate {
        platform.never()
    }
}

/// `Foundation.NSComparisonPredicate.Modifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSComparisonPredicate.Modifier")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsComparisonPredicateModifier(pub usize);

impl NsComparisonPredicateModifier {
    /// `Foundation.NSComparisonPredicate.Modifier.direct`.
    pub const DIRECT: NsComparisonPredicateModifier = NsComparisonPredicateModifier(0);

    /// `Foundation.NSComparisonPredicate.Modifier.all`.
    pub const ALL: NsComparisonPredicateModifier = NsComparisonPredicateModifier(1);

    /// `Foundation.NSComparisonPredicate.Modifier.any`.
    pub const ANY: NsComparisonPredicateModifier = NsComparisonPredicateModifier(2);
}

/// `Foundation.NSComparisonPredicate.Operator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSComparisonPredicate.Operator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsComparisonPredicateOperator(pub usize);

impl NsComparisonPredicateOperator {
    /// `Foundation.NSComparisonPredicate.Operator.lessThan`.
    pub const LESS_THAN: NsComparisonPredicateOperator = NsComparisonPredicateOperator(0);

    /// `Foundation.NSComparisonPredicate.Operator.lessThanOrEqualTo`.
    pub const LESS_THAN_OR_EQUAL_TO: NsComparisonPredicateOperator =
        NsComparisonPredicateOperator(1);

    /// `Foundation.NSComparisonPredicate.Operator.greaterThan`.
    pub const GREATER_THAN: NsComparisonPredicateOperator = NsComparisonPredicateOperator(2);

    /// `Foundation.NSComparisonPredicate.Operator.greaterThanOrEqualTo`.
    pub const GREATER_THAN_OR_EQUAL_TO: NsComparisonPredicateOperator =
        NsComparisonPredicateOperator(3);

    /// `Foundation.NSComparisonPredicate.Operator.equalTo`.
    pub const EQUAL_TO: NsComparisonPredicateOperator = NsComparisonPredicateOperator(4);

    /// `Foundation.NSComparisonPredicate.Operator.notEqualTo`.
    pub const NOT_EQUAL_TO: NsComparisonPredicateOperator = NsComparisonPredicateOperator(5);

    /// `Foundation.NSComparisonPredicate.Operator.matches`.
    pub const MATCHES: NsComparisonPredicateOperator = NsComparisonPredicateOperator(6);

    /// `Foundation.NSComparisonPredicate.Operator.like`.
    pub const LIKE: NsComparisonPredicateOperator = NsComparisonPredicateOperator(7);

    /// `Foundation.NSComparisonPredicate.Operator.beginsWith`.
    pub const BEGINS_WITH: NsComparisonPredicateOperator = NsComparisonPredicateOperator(8);

    /// `Foundation.NSComparisonPredicate.Operator.endsWith`.
    pub const ENDS_WITH: NsComparisonPredicateOperator = NsComparisonPredicateOperator(9);

    /// `Foundation.NSComparisonPredicate.Operator.in`.
    pub const IN: NsComparisonPredicateOperator = NsComparisonPredicateOperator(10);

    /// `Foundation.NSComparisonPredicate.Operator.customSelector`.
    pub const CUSTOM_SELECTOR: NsComparisonPredicateOperator = NsComparisonPredicateOperator(11);

    /// `Foundation.NSComparisonPredicate.Operator.contains`.
    pub const CONTAINS: NsComparisonPredicateOperator = NsComparisonPredicateOperator(99);

    /// `Foundation.NSComparisonPredicate.Operator.between`.
    pub const BETWEEN: NsComparisonPredicateOperator = NsComparisonPredicateOperator(100);
}

/// `Foundation.NSComparisonPredicate.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSComparisonPredicate.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsComparisonPredicateOptions(pub usize);

impl NsComparisonPredicateOptions {
    /// `Foundation.NSComparisonPredicate.Options.caseInsensitive`.
    pub const CASE_INSENSITIVE: NsComparisonPredicateOptions = NsComparisonPredicateOptions(1);

    /// `Foundation.NSComparisonPredicate.Options.diacriticInsensitive`.
    pub const DIACRITIC_INSENSITIVE: NsComparisonPredicateOptions = NsComparisonPredicateOptions(2);

    /// `Foundation.NSComparisonPredicate.Options.normalized`.
    pub const NORMALIZED: NsComparisonPredicateOptions = NsComparisonPredicateOptions(4);
}

impl std::ops::BitOr for NsComparisonPredicateOptions {
    type Output = NsComparisonPredicateOptions;

    fn bitor(self, other: NsComparisonPredicateOptions) -> NsComparisonPredicateOptions {
        NsComparisonPredicateOptions(self.0 | other.0)
    }
}
