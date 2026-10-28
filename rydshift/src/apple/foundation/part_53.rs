// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateVerbatimFormatStyle {
    /// `Foundation.Date.VerbatimFormatStyle.parseStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parseStrategy"))]
    pub fn parse_strategy(&self) -> DateParseStrategy {
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.attributedStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedStyle"))]
    pub fn attributed_style(&self) -> DateVerbatimFormatStyleAttributed {
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `Foundation.Date.VerbatimFormatStyle.Attributed`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.VerbatimFormatStyle.Attributed")
)]
pub struct DateVerbatimFormatStyleAttributed {
    pub(crate) absent: Absent,
}

impl Clone for DateVerbatimFormatStyleAttributed {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateVerbatimFormatStyleAttributed {
    /// `Foundation.Date.VerbatimFormatStyle.Attributed.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Date) -> AttributedString {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.Attributed.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> DateVerbatimFormatStyleAttributed {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.Attributed.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.Attributed.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.Attributed.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.Attributed.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.Attributed.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `Foundation.Decimal`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Decimal"))]
pub struct Decimal {
    pub(crate) absent: Absent,
}

impl Clone for Decimal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Decimal {
    /// `Foundation.Decimal.init(string:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:locale:)"))]
    pub fn with_string_locale(
        platform: Platform,
        string: &str,
        locale: Option<&Locale>,
    ) -> Option<Decimal> {
        let _ = (string, locale);
        platform.never()
    }

    /// `Foundation.Decimal.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Decimal.leastFiniteMagnitude`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leastFiniteMagnitude")
    )]
    pub fn least_finite_magnitude(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.greatestFiniteMagnitude`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "greatestFiniteMagnitude")
    )]
    pub fn greatest_finite_magnitude(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.leastNormalMagnitude`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leastNormalMagnitude")
    )]
    pub fn least_normal_magnitude(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.leastNonzeroMagnitude`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leastNonzeroMagnitude")
    )]
    pub fn least_nonzero_magnitude(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.pi`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pi"))]
    pub fn pi(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.quietNaN`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quietNaN"))]
    pub fn quiet_na_n(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.nan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nan"))]
    pub fn nan(platform: Platform) -> Decimal {
        platform.never()
    }

    /// `Foundation.Decimal.radix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "radix"))]
    pub fn radix(platform: Platform) -> isize {
        platform.never()
    }
}
