// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl PredicateExpressionsPredicateRegex {
    /// `Foundation.PredicateExpressions.PredicateRegex.stringRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stringRepresentation"))]
    pub fn string_representation(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PredicateExpressions.PredicateRegex.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.PredicateExpressions.VariableID`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateExpressions.VariableID")
)]
pub struct PredicateExpressionsVariableId {
    pub(crate) absent: Absent,
}

impl Clone for PredicateExpressionsVariableId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PredicateExpressionsVariableId {
    /// `Foundation.PredicateExpressions.VariableID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PresentationIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PresentationIntent")
)]
pub struct PresentationIntent {
    pub(crate) absent: Absent,
}

impl Clone for PresentationIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationIntent {
    /// `Foundation.PresentationIntent.components`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "components"))]
    pub fn components(&self) -> Vec<PresentationIntentIntentType> {
        match self.absent {}
    }

    /// Sets `Foundation.PresentationIntent.components`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "components", set))]
    pub fn set_components(&mut self, value: &[&PresentationIntentIntentType]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.init(types:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(types:)"))]
    pub fn with_types(
        platform: Platform,
        types: &[&PresentationIntentIntentType],
    ) -> PresentationIntent {
        let _ = types;
        platform.never()
    }

    /// `Foundation.PresentationIntent.isValid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValid"))]
    pub fn is_valid(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.indentationLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationLevel"))]
    pub fn indentation_level(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PresentationIntent.IntentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PresentationIntent.IntentType")
)]
pub struct PresentationIntentIntentType {
    pub(crate) absent: Absent,
}

impl Clone for PresentationIntentIntentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
