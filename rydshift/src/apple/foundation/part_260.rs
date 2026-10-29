// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Input> Predicate<Input> {
    /// `Foundation.Predicate.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Predicate.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.PredicateBindings`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateBindings")
)]
pub struct PredicateBindings {
    pub(crate) absent: Absent,
}

impl Clone for PredicateBindings {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.PredicateCodableConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateCodableConfiguration")
)]
pub struct PredicateCodableConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for PredicateCodableConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PredicateCodableConfiguration {
    /// `Foundation.PredicateCodableConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PredicateCodableConfiguration {
        platform.never()
    }

    /// `Foundation.PredicateCodableConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PredicateCodableConfiguration.allow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allow(_:)"))]
    pub fn allow(&mut self, other: &PredicateCodableConfiguration) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.PredicateCodableConfiguration.standardConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standardConfiguration")
    )]
    pub fn standard_configuration(platform: Platform) -> PredicateCodableConfiguration {
        platform.never()
    }
}

/// `Foundation.PredicateError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateError")
)]
pub struct PredicateError {
    pub(crate) absent: Absent,
}

impl Clone for PredicateError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PredicateError {
    /// `Foundation.PredicateError.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PredicateError.undefinedVariable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "undefinedVariable"))]
    pub fn undefined_variable(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.forceUnwrapFailure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "forceUnwrapFailure"))]
    pub fn force_unwrap_failure(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.forceCastFailure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "forceCastFailure"))]
    pub fn force_cast_failure(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.invalidInput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invalidInput"))]
    pub fn invalid_input(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PredicateExpressions.ArithmeticOperator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.PredicateExpressions.ArithmeticOperator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PredicateExpressionsArithmeticOperator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "add"))]
    Add,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "subtract"))]
    Subtract,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "multiply"))]
    Multiply,
}

/// `Foundation.PredicateExpressions.ComparisonOperator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.PredicateExpressions.ComparisonOperator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PredicateExpressionsComparisonOperator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lessThan"))]
    LessThan,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lessThanOrEqual"))]
    LessThanOrEqual,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "greaterThan"))]
    GreaterThan,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "greaterThanOrEqual"))]
    GreaterThanOrEqual,
}

/// `Foundation.PredicateExpressions.KeyPath.CommonKeyPathKind`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.PredicateExpressions.KeyPath.CommonKeyPathKind")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PredicateExpressionsKeyPathCommonKeyPathKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collectionCount"))]
    CollectionCount,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collectionIsEmpty"))]
    CollectionIsEmpty,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collectionFirst"))]
    CollectionFirst,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bidirectionalCollectionLast"))]
    BidirectionalCollectionLast,
}

/// `Foundation.PredicateExpressions.NilLiteral`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateExpressions.NilLiteral")
)]
pub struct PredicateExpressionsNilLiteral<Wrapped> {
    pub(crate) absent: Absent,
    wrapped: PhantomData<Wrapped>,
}

impl<Wrapped> Clone for PredicateExpressionsNilLiteral<Wrapped> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.wrapped;
        match self.absent {}
    }
}

impl<Wrapped> PredicateExpressionsNilLiteral<Wrapped> {
    /// `Foundation.PredicateExpressions.NilLiteral.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PredicateExpressionsNilLiteral<Wrapped> {
        platform.never()
    }
}

/// `Foundation.PredicateExpressions.PredicateRegex`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateExpressions.PredicateRegex")
)]
pub struct PredicateExpressionsPredicateRegex {
    pub(crate) absent: Absent,
}

impl Clone for PredicateExpressionsPredicateRegex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
