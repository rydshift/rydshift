// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.AttributeScopes.FoundationAttributes.MeasurementAttribute.Component`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.MeasurementAttribute.Component"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesMeasurementAttributeComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "value"))]
    Value,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unit"))]
    Unit,
}

/// `Foundation.AttributeScopes.FoundationAttributes.NumberFormatAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.AttributeScopes.FoundationAttributes.NumberFormatAttributes"
    )
)]
pub struct AttributeScopesFoundationAttributesNumberFormatAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesFoundationAttributesNumberFormatAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.AttributeScopes.FoundationAttributes.NumberFormatAttributes.NumberPartAttribute.NumberPart`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.NumberFormatAttributes.NumberPartAttribute.NumberPart"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesNumberFormatAttributesNumberPartAttributeNumberPart {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "integer"))]
    Integer,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fraction"))]
    Fraction,
}

/// `Foundation.AttributeScopes.FoundationAttributes.NumberFormatAttributes.SymbolAttribute.Symbol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.NumberFormatAttributes.SymbolAttribute.Symbol"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesNumberFormatAttributesSymbolAttributeSymbol {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "groupingSeparator"))]
    GroupingSeparator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sign"))]
    Sign,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decimalSeparator"))]
    DecimalSeparator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "currency"))]
    Currency,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "percent"))]
    Percent,
}

/// `Foundation.AttributeScopes.FoundationAttributes.PersonNameComponentAttribute.Component`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.PersonNameComponentAttribute.Component"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesPersonNameComponentAttributeComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "givenName"))]
    GivenName,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "familyName"))]
    FamilyName,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "middleName"))]
    MiddleName,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "namePrefix"))]
    NamePrefix,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nameSuffix"))]
    NameSuffix,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nickname"))]
    Nickname,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "delimiter"))]
    Delimiter,
}

/// `Foundation.AttributedString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString")
)]
pub struct AttributedString {
    pub(crate) absent: Absent,
}

impl Clone for AttributedString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedString {
    /// `Foundation.AttributedString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributedString {
        platform.never()
    }

    /// `Foundation.AttributedString.init(_:attributes:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:attributes:)"))]
    pub fn with_attributes(
        platform: Platform,
        string: &str,
        attributes: &AttributeContainer,
    ) -> AttributedString {
        let _ = (string, attributes);
        platform.never()
    }

    /// `Foundation.AttributedString.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_substring(
        platform: Platform,
        substring: &AttributedSubstring,
    ) -> AttributedString {
        let _ = substring;
        platform.never()
    }

    /// `Foundation.AttributedString.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> AttributedString {
        let _ = value;
        platform.never()
    }

    /// `Foundation.AttributedString.setAttributes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAttributes(_:)"))]
    pub fn set_attributes(&mut self, attributes: &AttributeContainer) {
        let _ = attributes;
        match self.absent {}
    }

    /// `Foundation.AttributedString.mergeAttributes(_:mergePolicy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mergeAttributes(_:mergePolicy:)")
    )]
    pub fn merge_attributes(
        &mut self,
        attributes: &AttributeContainer,
        merge_policy: AttributedStringAttributeMergePolicy,
    ) {
        let _ = (attributes, merge_policy);
        match self.absent {}
    }

    /// `Foundation.AttributedString.replaceAttributes(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceAttributes(_:with:)"))]
    pub fn replace_attributes(
        &mut self,
        attributes: &AttributeContainer,
        others: &AttributeContainer,
    ) {
        let _ = (attributes, others);
        match self.absent {}
    }

    /// `Foundation.AttributedString.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
