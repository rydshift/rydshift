// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Iso8601DateFormatterOptions {
    /// `Foundation.ISO8601DateFormatter.Options.withYear`.
    pub const WITH_YEAR: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(1);

    /// `Foundation.ISO8601DateFormatter.Options.withMonth`.
    pub const WITH_MONTH: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(2);

    /// `Foundation.ISO8601DateFormatter.Options.withWeekOfYear`.
    pub const WITH_WEEK_OF_YEAR: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(4);

    /// `Foundation.ISO8601DateFormatter.Options.withDay`.
    pub const WITH_DAY: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(16);

    /// `Foundation.ISO8601DateFormatter.Options.withTime`.
    pub const WITH_TIME: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(32);

    /// `Foundation.ISO8601DateFormatter.Options.withTimeZone`.
    pub const WITH_TIME_ZONE: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(64);

    /// `Foundation.ISO8601DateFormatter.Options.withSpaceBetweenDateAndTime`.
    pub const WITH_SPACE_BETWEEN_DATE_AND_TIME: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(128);

    /// `Foundation.ISO8601DateFormatter.Options.withDashSeparatorInDate`.
    pub const WITH_DASH_SEPARATOR_IN_DATE: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(256);

    /// `Foundation.ISO8601DateFormatter.Options.withColonSeparatorInTime`.
    pub const WITH_COLON_SEPARATOR_IN_TIME: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(512);

    /// `Foundation.ISO8601DateFormatter.Options.withColonSeparatorInTimeZone`.
    pub const WITH_COLON_SEPARATOR_IN_TIME_ZONE: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(1024);

    /// `Foundation.ISO8601DateFormatter.Options.withFractionalSeconds`.
    pub const WITH_FRACTIONAL_SECONDS: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(2048);

    /// `Foundation.ISO8601DateFormatter.Options.withFullDate`.
    pub const WITH_FULL_DATE: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(275);

    /// `Foundation.ISO8601DateFormatter.Options.withFullTime`.
    pub const WITH_FULL_TIME: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(1632);

    /// `Foundation.ISO8601DateFormatter.Options.withInternetDateTime`.
    pub const WITH_INTERNET_DATE_TIME: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(1907);
}

/// `Foundation.JSONDecoder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.JSONDecoder"))]
pub struct JsonDecoder {
    pub(crate) absent: Absent,
}

impl Clone for JsonDecoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonDecoder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &JsonDecoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl JsonDecoder {
    /// `Foundation.JSONDecoder.allowsJSON5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsJSON5"))]
    pub fn allows_json5(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.JSONDecoder.allowsJSON5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsJSON5", set))]
    pub fn set_allows_json5(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.JSONDecoder.assumesTopLevelDictionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesTopLevelDictionary"))]
    pub fn assumes_top_level_dictionary(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.JSONDecoder.assumesTopLevelDictionary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "assumesTopLevelDictionary", set)
    )]
    pub fn set_assumes_top_level_dictionary(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.JSONDecoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> JsonDecoder {
        platform.never()
    }
}

/// `Foundation.JSONEncoder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.JSONEncoder"))]
pub struct JsonEncoder {
    pub(crate) absent: Absent,
}

impl Clone for JsonEncoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonEncoder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &JsonEncoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl JsonEncoder {
    /// `Foundation.JSONEncoder.outputFormatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormatting"))]
    pub fn output_formatting(&self) -> JsonEncoderOutputFormatting {
        match self.absent {}
    }

    /// Sets `Foundation.JSONEncoder.outputFormatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormatting", set))]
    pub fn set_output_formatting(&self, value: &JsonEncoderOutputFormatting) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.JSONEncoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> JsonEncoder {
        platform.never()
    }
}

/// `Foundation.JSONEncoder.OutputFormatting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.JSONEncoder.OutputFormatting")
)]
pub struct JsonEncoderOutputFormatting {
    pub(crate) absent: Absent,
}

impl Clone for JsonEncoderOutputFormatting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonEncoderOutputFormatting {
    /// `Foundation.JSONEncoder.OutputFormatting.prettyPrinted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "prettyPrinted"))]
    pub fn pretty_printed(platform: Platform) -> JsonEncoderOutputFormatting {
        platform.never()
    }

    /// `Foundation.JSONEncoder.OutputFormatting.sortedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sortedKeys"))]
    pub fn sorted_keys(platform: Platform) -> JsonEncoderOutputFormatting {
        platform.never()
    }

    /// `Foundation.JSONEncoder.OutputFormatting.withoutEscapingSlashes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "withoutEscapingSlashes")
    )]
    pub fn without_escaping_slashes(platform: Platform) -> JsonEncoderOutputFormatting {
        platform.never()
    }
}
