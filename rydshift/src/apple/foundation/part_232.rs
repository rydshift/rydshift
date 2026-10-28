// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatStyleConfigurationPrecision {
    /// `Foundation.NumberFormatStyleConfiguration.Precision.significantDigits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "significantDigits(_:)")
    )]
    pub fn significant_digits(
        platform: Platform,
        digits: isize,
    ) -> NumberFormatStyleConfigurationPrecision {
        let _ = digits;
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Precision.integerAndFractionLength(integer:fraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "integerAndFractionLength(integer:fraction:)")
    )]
    pub fn integer_and_fraction_length(
        platform: Platform,
        integer: isize,
        fraction: isize,
    ) -> NumberFormatStyleConfigurationPrecision {
        let _ = (integer, fraction);
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Precision.integerLength(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "integerLength(_:)"))]
    pub fn integer_length(
        platform: Platform,
        length: isize,
    ) -> NumberFormatStyleConfigurationPrecision {
        let _ = length;
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Precision.fractionLength(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fractionLength(_:)"))]
    pub fn fraction_length(
        platform: Platform,
        length: isize,
    ) -> NumberFormatStyleConfigurationPrecision {
        let _ = length;
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Precision.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy"
    )
)]
pub struct NumberFormatStyleConfigurationSignDisplayStrategy {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationSignDisplayStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationSignDisplayStrategy {
    /// `Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NumberFormatStyleConfigurationSignDisplayStrategy {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> NumberFormatStyleConfigurationSignDisplayStrategy {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy.always(includingZero:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "always(includingZero:)")
    )]
    pub fn always(
        platform: Platform,
        including_zero: bool,
    ) -> NumberFormatStyleConfigurationSignDisplayStrategy {
        let _ = including_zero;
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.SignDisplayStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NumberFormatter"))]
pub struct NumberFormatter {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NumberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NumberFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NumberFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NumberFormatter {
    /// `Foundation.NumberFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string(&self, number: &NsNumber) -> Option<String> {
        let _ = number;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.number(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "number(from:)"))]
    pub fn number(&self, string: &str) -> Option<NsNumber> {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.localizedString(from:number:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(from:number:)")
    )]
    pub fn localized_string(
        platform: Platform,
        num: &NsNumber,
        nstyle: NumberFormatterStyle,
    ) -> String {
        let _ = (num, nstyle);
        platform.never()
    }

    /// `Foundation.NumberFormatter.defaultFormatterBehavior()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultFormatterBehavior()")
    )]
    pub fn default_formatter_behavior(platform: Platform) -> NumberFormatterBehavior {
        platform.never()
    }

    /// `Foundation.NumberFormatter.setDefaultFormatterBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setDefaultFormatterBehavior(_:)")
    )]
    pub fn set_default_formatter_behavior(platform: Platform, behavior: NumberFormatterBehavior) {
        let _ = behavior;
        platform.never()
    }

    /// `Foundation.NumberFormatter.minimumGroupingDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumGroupingDigits"))]
    pub fn minimum_grouping_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minimumGroupingDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumGroupingDigits", set)
    )]
    pub fn set_minimum_grouping_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.numberStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberStyle"))]
    pub fn number_style(&self) -> NumberFormatterStyle {
        match self.absent {}
    }
}
