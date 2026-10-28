// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponentsFormatterUnitsStyle {
    /// `Foundation.DateComponentsFormatter.UnitsStyle.positional`.
    pub const POSITIONAL: DateComponentsFormatterUnitsStyle = DateComponentsFormatterUnitsStyle(0);

    /// `Foundation.DateComponentsFormatter.UnitsStyle.abbreviated`.
    pub const ABBREVIATED: DateComponentsFormatterUnitsStyle = DateComponentsFormatterUnitsStyle(1);

    /// `Foundation.DateComponentsFormatter.UnitsStyle.short`.
    pub const SHORT: DateComponentsFormatterUnitsStyle = DateComponentsFormatterUnitsStyle(2);

    /// `Foundation.DateComponentsFormatter.UnitsStyle.full`.
    pub const FULL: DateComponentsFormatterUnitsStyle = DateComponentsFormatterUnitsStyle(3);

    /// `Foundation.DateComponentsFormatter.UnitsStyle.spellOut`.
    pub const SPELL_OUT: DateComponentsFormatterUnitsStyle = DateComponentsFormatterUnitsStyle(4);

    /// `Foundation.DateComponentsFormatter.UnitsStyle.brief`.
    pub const BRIEF: DateComponentsFormatterUnitsStyle = DateComponentsFormatterUnitsStyle(5);
}

/// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        raw = "Foundation.DateComponentsFormatter.ZeroFormattingBehavior",
        options
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DateComponentsFormatterZeroFormattingBehavior(pub usize);

impl std::ops::BitOr for DateComponentsFormatterZeroFormattingBehavior {
    type Output = DateComponentsFormatterZeroFormattingBehavior;

    fn bitor(
        self,
        other: DateComponentsFormatterZeroFormattingBehavior,
    ) -> DateComponentsFormatterZeroFormattingBehavior {
        DateComponentsFormatterZeroFormattingBehavior(self.0 | other.0)
    }
}

impl DateComponentsFormatterZeroFormattingBehavior {
    /// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior.default`.
    pub const DEFAULT: DateComponentsFormatterZeroFormattingBehavior =
        DateComponentsFormatterZeroFormattingBehavior(1);

    /// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior.dropLeading`.
    pub const DROP_LEADING: DateComponentsFormatterZeroFormattingBehavior =
        DateComponentsFormatterZeroFormattingBehavior(2);

    /// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior.dropMiddle`.
    pub const DROP_MIDDLE: DateComponentsFormatterZeroFormattingBehavior =
        DateComponentsFormatterZeroFormattingBehavior(4);

    /// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior.dropTrailing`.
    pub const DROP_TRAILING: DateComponentsFormatterZeroFormattingBehavior =
        DateComponentsFormatterZeroFormattingBehavior(8);

    /// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior.dropAll`.
    pub const DROP_ALL: DateComponentsFormatterZeroFormattingBehavior =
        DateComponentsFormatterZeroFormattingBehavior(14);

    /// `Foundation.DateComponentsFormatter.ZeroFormattingBehavior.pad`.
    pub const PAD: DateComponentsFormatterZeroFormattingBehavior =
        DateComponentsFormatterZeroFormattingBehavior(65536);
}

/// `Foundation.Date.FormatString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatString")
)]
pub struct DateFormatString {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatString {
    /// `Foundation.Date.FormatString.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.init(stringInterpolation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringInterpolation:)"))]
    pub fn with_string_interpolation(
        platform: Platform,
        string_interpolation: &DateFormatStringStringInterpolation,
    ) -> DateFormatString {
        let _ = string_interpolation;
        platform.never()
    }

    /// `Foundation.Date.FormatString.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> DateFormatString {
        let _ = value;
        platform.never()
    }
}

/// `Foundation.Date.FormatString.StringInterpolation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatString.StringInterpolation")
)]
pub struct DateFormatStringStringInterpolation {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStringStringInterpolation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
