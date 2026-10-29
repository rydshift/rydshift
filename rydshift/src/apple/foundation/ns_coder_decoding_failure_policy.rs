// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSCoder.DecodingFailurePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCoder.DecodingFailurePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCoderDecodingFailurePolicy(pub isize);

impl NsCoderDecodingFailurePolicy {
    /// `Foundation.NSCoder.DecodingFailurePolicy.raiseException`.
    pub const RAISE_EXCEPTION: NsCoderDecodingFailurePolicy = NsCoderDecodingFailurePolicy(0);

    /// `Foundation.NSCoder.DecodingFailurePolicy.setErrorAndReturn`.
    pub const SET_ERROR_AND_RETURN: NsCoderDecodingFailurePolicy = NsCoderDecodingFailurePolicy(1);
}

/// `any Foundation.NSCoding`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.NSCoding"))]
pub struct AnyNsCoding {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCoding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCoding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCoding) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSCollectionChangeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCollectionChangeType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionChangeType(pub isize);

impl NsCollectionChangeType {
    /// `Foundation.NSCollectionChangeType.insert`.
    pub const INSERT: NsCollectionChangeType = NsCollectionChangeType(0);

    /// `Foundation.NSCollectionChangeType.remove`.
    pub const REMOVE: NsCollectionChangeType = NsCollectionChangeType(1);
}

/// `Foundation.NSComparisonPredicate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSComparisonPredicate")
)]
pub struct NsComparisonPredicate {
    pub(crate) absent: Absent,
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

    /// `Foundation.NSComparisonPredicate.init(format:argumentArray:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(format:argumentArray:)"))]
    pub fn with_format_argument_array(
        platform: Platform,
        predicate_format: &str,
        arguments: Option<&[&NsObject]>,
    ) -> NsComparisonPredicate {
        let _ = (predicate_format, arguments);
        platform.never()
    }

    /// `Foundation.NSComparisonPredicate.init(fromMetadataQueryString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fromMetadataQueryString:)", available = "macOS 15.0")
    )]
    pub fn with_from_metadata_query_string(
        platform: Platform,
        query_string: &str,
    ) -> Option<NsComparisonPredicate> {
        let _ = query_string;
        platform.never()
    }

    /// `Foundation.NSComparisonPredicate.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value(platform: Platform, value: bool) -> NsComparisonPredicate {
        let _ = value;
        platform.never()
    }
}

impl NsComparisonPredicate {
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
