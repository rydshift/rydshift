// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.PredicateExpressions.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateExpressions.Value")
)]
pub struct PredicateExpressionsValue<Output> {
    pub(crate) absent: Absent,
    output: PhantomData<Output>,
}

impl<Output> Clone for PredicateExpressionsValue<Output> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.output;
        match self.absent {}
    }
}

impl<Output> PredicateExpressionsValue<Output> {
    /// `Foundation.PredicateExpressions.Value.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> Output
    where
        Output: Copy,
    {
        match self.absent {}
    }

    /// `Foundation.PredicateExpressions.Value.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, value: Output) -> PredicateExpressionsValue<Output>
    where
        Output: Copy,
    {
        let _ = value;
        platform.never()
    }

    /// `Foundation.PredicateExpressions.Value.evaluate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "evaluate(_:)"))]
    pub fn evaluate(&self, bindings: &PredicateBindings) -> Output
    where
        Output: Copy,
    {
        let _ = bindings;
        match self.absent {}
    }

    /// `Foundation.PredicateExpressions.Value.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.PredicateExpressions.Variable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateExpressions.Variable")
)]
pub struct PredicateExpressionsVariable<Output> {
    pub(crate) absent: Absent,
    output: PhantomData<Output>,
}

impl<Output> Clone for PredicateExpressionsVariable<Output> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.output;
        match self.absent {}
    }
}

impl<Output> PredicateExpressionsVariable<Output> {
    /// `Foundation.PredicateExpressions.Variable.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> PredicateExpressionsVariableId {
        match self.absent {}
    }

    /// `Foundation.PredicateExpressions.Variable.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PredicateExpressionsVariable<Output> {
        platform.never()
    }

    /// `Foundation.PredicateExpressions.Variable.evaluate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "evaluate(_:)", throws))]
    pub fn evaluate(&self, bindings: &PredicateBindings) -> Result<Output, Error>
    where
        Output: Copy,
    {
        let _ = bindings;
        match self.absent {}
    }

    /// `Foundation.PredicateExpressions.Variable.description`.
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
