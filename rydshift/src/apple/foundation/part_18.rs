// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CalendarRecurrenceRuleEnd {
    /// `Foundation.Calendar.RecurrenceRule.End.afterOccurrences(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "afterOccurrences(_:)"))]
    pub fn after_occurrences(platform: Platform, count: isize) -> CalendarRecurrenceRuleEnd {
        let _ = count;
        platform.never()
    }

    /// `Foundation.Calendar.RecurrenceRule.End.afterDate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "afterDate(_:)"))]
    pub fn after_date(platform: Platform, date: &Date) -> CalendarRecurrenceRuleEnd {
        let _ = date;
        platform.never()
    }

    /// `Foundation.Calendar.RecurrenceRule.End.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> CalendarRecurrenceRuleEnd {
        platform.never()
    }

    /// `Foundation.Calendar.RecurrenceRule.End.occurrences`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "occurrences",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn occurrences(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> Option<isize> {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.End.date`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "date",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn date(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> Option<Date> {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.End.description`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "description",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn description(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> String {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.End.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hashValue",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn hash_value(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> isize {
        let _ = since;
        match self.absent {}
    }
}

/// `Foundation.Calendar.RecurrenceRule.Frequency`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Calendar.RecurrenceRule.Frequency")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CalendarRecurrenceRuleFrequency {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minutely"))]
    Minutely,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hourly"))]
    Hourly,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "daily"))]
    Daily,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "weekly"))]
    Weekly,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "monthly"))]
    Monthly,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yearly"))]
    Yearly,
}

/// `Foundation.Calendar.RecurrenceRule.Month`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Calendar.RecurrenceRule.Month")
)]
pub struct CalendarRecurrenceRuleMonth {
    pub(crate) absent: Absent,
}

impl Clone for CalendarRecurrenceRuleMonth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CalendarRecurrenceRuleMonth {
    /// `Foundation.Calendar.RecurrenceRule.Month.index`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "index"))]
    pub fn index_(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.Month.index`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "index", set))]
    pub fn set_index(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.Month.isLeap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeap"))]
    pub fn is_leap(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.Month.isLeap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeap", set))]
    pub fn set_is_leap(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.Month.init(_:isLeap:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:isLeap:)"))]
    pub fn with_is_leap(
        platform: Platform,
        index: isize,
        is_leap: bool,
    ) -> CalendarRecurrenceRuleMonth {
        let _ = (index, is_leap);
        platform.never()
    }

    /// `Foundation.Calendar.RecurrenceRule.Month.init(integerLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integerLiteral:)"))]
    pub fn with_integer_literal(platform: Platform, value: isize) -> CalendarRecurrenceRuleMonth {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Calendar.RecurrenceRule.Month.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hashValue",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn hash_value(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> isize {
        let _ = since;
        match self.absent {}
    }
}

/// `Foundation.Calendar.RepeatedTimePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Calendar.RepeatedTimePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CalendarRepeatedTimePolicy {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "first"))]
    First,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "last"))]
    Last,
}

/// `Foundation.Calendar.SearchDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Calendar.SearchDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CalendarSearchDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forward"))]
    Forward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "backward"))]
    Backward,
}

/// `Foundation.CharacterSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.CharacterSet"))]
pub struct CharacterSet {
    pub(crate) absent: Absent,
}

impl Clone for CharacterSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
