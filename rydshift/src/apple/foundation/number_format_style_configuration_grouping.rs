// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NumberFormatStyleConfiguration.Grouping`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NumberFormatStyleConfiguration.Grouping")
)]
pub struct NumberFormatStyleConfigurationGrouping {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationGrouping {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationGrouping {
    /// `Foundation.NumberFormatStyleConfiguration.Grouping.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NumberFormatStyleConfigurationGrouping {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Grouping.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> NumberFormatStyleConfigurationGrouping {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Grouping.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.Grouping.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.Notation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NumberFormatStyleConfiguration.Notation")
)]
pub struct NumberFormatStyleConfigurationNotation {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationNotation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationNotation {
    /// `Foundation.NumberFormatStyleConfiguration.Notation.scientific`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scientific"))]
    pub fn scientific(platform: Platform) -> NumberFormatStyleConfigurationNotation {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NumberFormatStyleConfigurationNotation {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.compactName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compactName"))]
    pub fn compact_name(platform: Platform) -> NumberFormatStyleConfigurationNotation {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.Precision`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NumberFormatStyleConfiguration.Precision")
)]
pub struct NumberFormatStyleConfigurationPrecision {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationPrecision {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
