// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl std::ops::BitOr for NsComparisonPredicateOptions {
    type Output = NsComparisonPredicateOptions;

    fn bitor(self, other: NsComparisonPredicateOptions) -> NsComparisonPredicateOptions {
        NsComparisonPredicateOptions(self.0 | other.0)
    }
}

impl NsComparisonPredicateOptions {
    /// `Foundation.NSComparisonPredicate.Options.caseInsensitive`.
    pub const CASE_INSENSITIVE: NsComparisonPredicateOptions = NsComparisonPredicateOptions(1);

    /// `Foundation.NSComparisonPredicate.Options.diacriticInsensitive`.
    pub const DIACRITIC_INSENSITIVE: NsComparisonPredicateOptions = NsComparisonPredicateOptions(2);

    /// `Foundation.NSComparisonPredicate.Options.normalized`.
    pub const NORMALIZED: NsComparisonPredicateOptions = NsComparisonPredicateOptions(4);
}

/// `Foundation.NSCompoundPredicate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSCompoundPredicate")
)]
pub struct NsCompoundPredicate {
    pub(crate) absent: Absent,
}

impl Clone for NsCompoundPredicate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCompoundPredicate {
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

    /// The value, where `object` is a `Foundation.NSCompoundPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCompoundPredicate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCompoundPredicate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCompoundPredicate {
    /// `Foundation.NSCompoundPredicate.init(type:subpredicates:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:subpredicates:)"))]
    pub fn with_type_subpredicates(
        platform: Platform,
        type_: NsCompoundPredicateLogicalType,
        subpredicates: &[&NsPredicate],
    ) -> NsCompoundPredicate {
        let _ = (type_, subpredicates);
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsCompoundPredicate> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.compoundPredicateType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compoundPredicateType"))]
    pub fn compound_predicate_type(&self) -> NsCompoundPredicateLogicalType {
        match self.absent {}
    }

    /// `Foundation.NSCompoundPredicate.init(andPredicateWithSubpredicates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(andPredicateWithSubpredicates:)")
    )]
    pub fn with_and_predicate_with_subpredicates(
        platform: Platform,
        subpredicates: &[&NsPredicate],
    ) -> NsCompoundPredicate {
        let _ = subpredicates;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(orPredicateWithSubpredicates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(orPredicateWithSubpredicates:)")
    )]
    pub fn with_or_predicate_with_subpredicates(
        platform: Platform,
        subpredicates: &[&NsPredicate],
    ) -> NsCompoundPredicate {
        let _ = subpredicates;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(notPredicateWithSubpredicate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(notPredicateWithSubpredicate:)")
    )]
    pub fn with_not_predicate_with_subpredicate(
        platform: Platform,
        predicate: &NsPredicate,
    ) -> NsCompoundPredicate {
        let _ = predicate;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(format:argumentArray:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(format:argumentArray:)"))]
    pub fn with_format_argument_array(
        platform: Platform,
        predicate_format: &str,
        arguments: Option<&[&NsObject]>,
    ) -> NsCompoundPredicate {
        let _ = (predicate_format, arguments);
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(fromMetadataQueryString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fromMetadataQueryString:)", available = "macOS 15.0")
    )]
    pub fn with_from_metadata_query_string(
        platform: Platform,
        query_string: &str,
    ) -> Option<NsCompoundPredicate> {
        let _ = query_string;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value(platform: Platform, value: bool) -> NsCompoundPredicate {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCompoundPredicate {
        platform.never()
    }
}

/// `Foundation.NSCompoundPredicate.LogicalType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCompoundPredicate.LogicalType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCompoundPredicateLogicalType(pub usize);
