// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.AttributedString.MarkdownParsingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.MarkdownParsingOptions")
)]
pub struct AttributedStringMarkdownParsingOptions {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringMarkdownParsingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringMarkdownParsingOptions {
    /// `Foundation.AttributedString.MarkdownParsingOptions.allowsExtendedAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsExtendedAttributes"))]
    pub fn allows_extended_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.allowsExtendedAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExtendedAttributes", set)
    )]
    pub fn set_allows_extended_attributes(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.interpretedSyntax`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interpretedSyntax"))]
    pub fn interpreted_syntax(&self) -> AttributedStringMarkdownParsingOptionsInterpretedSyntax {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.interpretedSyntax`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interpretedSyntax", set))]
    pub fn set_interpreted_syntax(
        &mut self,
        value: AttributedStringMarkdownParsingOptionsInterpretedSyntax,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.failurePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "failurePolicy"))]
    pub fn failure_policy(&self) -> AttributedStringMarkdownParsingOptionsFailurePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.failurePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "failurePolicy", set))]
    pub fn set_failure_policy(
        &mut self,
        value: AttributedStringMarkdownParsingOptionsFailurePolicy,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode", set))]
    pub fn set_language_code(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.appliesSourcePositionAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appliesSourcePositionAttributes")
    )]
    pub fn applies_source_position_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.appliesSourcePositionAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appliesSourcePositionAttributes", set)
    )]
    pub fn set_applies_source_position_attributes(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl AttributedStringMarkdownParsingOptions {
    /// `Foundation.AttributedString.MarkdownParsingOptions.init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:)"
        )
    )]
    pub fn with_allows_extended_attributes_interpreted_syntax_failure_policy_language_code(
        platform: Platform,
        allows_extended_attributes: bool,
        interpreted_syntax: AttributedStringMarkdownParsingOptionsInterpretedSyntax,
        failure_policy: AttributedStringMarkdownParsingOptionsFailurePolicy,
        language_code: Option<&str>,
    ) -> AttributedStringMarkdownParsingOptions {
        let _ = (
            allows_extended_attributes,
            interpreted_syntax,
            failure_policy,
            language_code,
        );
        platform.never()
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:appliesSourcePositionAttributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:appliesSourcePositionAttributes:)"
        )
    )]
    pub fn with_allows_extended_attributes_interpreted_syntax_failure_policy_language_code_applies_source_position_attributes(
        platform: Platform,
        allows_extended_attributes: bool,
        interpreted_syntax: AttributedStringMarkdownParsingOptionsInterpretedSyntax,
        failure_policy: AttributedStringMarkdownParsingOptionsFailurePolicy,
        language_code: Option<&str>,
        applies_source_position_attributes: bool,
    ) -> AttributedStringMarkdownParsingOptions {
        let _ = (
            allows_extended_attributes,
            interpreted_syntax,
            failure_policy,
            language_code,
            applies_source_position_attributes,
        );
        platform.never()
    }
}

/// `Foundation.AttributedString.MarkdownParsingOptions.FailurePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributedString.MarkdownParsingOptions.FailurePolicy"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributedStringMarkdownParsingOptionsFailurePolicy {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "throwError"))]
    ThrowError,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "returnPartiallyParsedIfPossible")
    )]
    ReturnPartiallyParsedIfPossible,
}

/// `Foundation.AttributedString.MarkdownParsingOptions.InterpretedSyntax`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributedString.MarkdownParsingOptions.InterpretedSyntax"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributedStringMarkdownParsingOptionsInterpretedSyntax {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "full"))]
    Full,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inlineOnly"))]
    InlineOnly,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "inlineOnlyPreservingWhitespace")
    )]
    InlineOnlyPreservingWhitespace,
}

/// `Foundation.AttributedString.MarkdownSourcePosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.MarkdownSourcePosition")
)]
pub struct AttributedStringMarkdownSourcePosition {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringMarkdownSourcePosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
