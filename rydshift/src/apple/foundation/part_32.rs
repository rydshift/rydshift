// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponentsFormatter {
    /// Sets `Foundation.DateComponentsFormatter.zeroFormattingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "zeroFormattingBehavior", set)
    )]
    pub fn set_zero_formatting_behavior(
        &self,
        value: DateComponentsFormatterZeroFormattingBehavior,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.referenceDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceDate"))]
    pub fn reference_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.referenceDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceDate", set))]
    pub fn set_reference_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.allowsFractionalUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFractionalUnits"))]
    pub fn allows_fractional_units(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.allowsFractionalUnits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsFractionalUnits", set)
    )]
    pub fn set_allows_fractional_units(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.maximumUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumUnitCount"))]
    pub fn maximum_unit_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.maximumUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumUnitCount", set))]
    pub fn set_maximum_unit_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.collapsesLargestUnit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsesLargestUnit"))]
    pub fn collapses_largest_unit(&self) -> bool {
        match self.absent {}
    }
}

impl DateComponentsFormatter {
    /// Sets `Foundation.DateComponentsFormatter.collapsesLargestUnit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsesLargestUnit", set))]
    pub fn set_collapses_largest_unit(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.includesApproximationPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesApproximationPhrase")
    )]
    pub fn includes_approximation_phrase(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.includesApproximationPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesApproximationPhrase", set)
    )]
    pub fn set_includes_approximation_phrase(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.includesTimeRemainingPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesTimeRemainingPhrase")
    )]
    pub fn includes_time_remaining_phrase(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.includesTimeRemainingPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesTimeRemainingPhrase", set)
    )]
    pub fn set_includes_time_remaining_phrase(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<DateComponentsFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.DateComponentsFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DateComponentsFormatter {
        platform.never()
    }
}

/// `Foundation.DateComponentsFormatter.UnitsStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.DateComponentsFormatter.UnitsStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DateComponentsFormatterUnitsStyle(pub isize);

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

impl std::ops::BitOr for DateComponentsFormatterZeroFormattingBehavior {
    type Output = DateComponentsFormatterZeroFormattingBehavior;

    fn bitor(
        self,
        other: DateComponentsFormatterZeroFormattingBehavior,
    ) -> DateComponentsFormatterZeroFormattingBehavior {
        DateComponentsFormatterZeroFormattingBehavior(self.0 | other.0)
    }
}
