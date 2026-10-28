// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CalendarRecurrenceRule {
    /// `Foundation.Calendar.RecurrenceRule.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.matchingPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "matchingPolicy"))]
    pub fn matching_policy(&self) -> CalendarMatchingPolicy {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.matchingPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "matchingPolicy", set))]
    pub fn set_matching_policy(&mut self, value: CalendarMatchingPolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.repeatedTimePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "repeatedTimePolicy"))]
    pub fn repeated_time_policy(&self) -> CalendarRepeatedTimePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.repeatedTimePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "repeatedTimePolicy", set))]
    pub fn set_repeated_time_policy(&mut self, value: CalendarRepeatedTimePolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency"))]
    pub fn frequency(&self) -> CalendarRecurrenceRuleFrequency {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency", set))]
    pub fn set_frequency(&mut self, value: CalendarRecurrenceRuleFrequency) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.interval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interval"))]
    pub fn interval(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.interval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interval", set))]
    pub fn set_interval(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl CalendarRecurrenceRule {
    /// `Foundation.Calendar.RecurrenceRule.end`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "end"))]
    pub fn end(&self) -> CalendarRecurrenceRuleEnd {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.end`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "end", set))]
    pub fn set_end(&mut self, value: &CalendarRecurrenceRuleEnd) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.seconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "seconds"))]
    pub fn seconds(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.seconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "seconds", set))]
    pub fn set_seconds(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.minutes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minutes"))]
    pub fn minutes(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.minutes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minutes", set))]
    pub fn set_minutes(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.hours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hours"))]
    pub fn hours(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.hours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hours", set))]
    pub fn set_hours(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.daysOfTheMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "daysOfTheMonth"))]
    pub fn days_of_the_month(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.daysOfTheMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "daysOfTheMonth", set))]
    pub fn set_days_of_the_month(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }
}

impl CalendarRecurrenceRule {
    /// `Foundation.Calendar.RecurrenceRule.daysOfTheYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "daysOfTheYear"))]
    pub fn days_of_the_year(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.daysOfTheYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "daysOfTheYear", set))]
    pub fn set_days_of_the_year(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.months`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "months"))]
    pub fn months(&self) -> Vec<CalendarRecurrenceRuleMonth> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.months`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "months", set))]
    pub fn set_months(&mut self, value: &[&CalendarRecurrenceRuleMonth]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.weeks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weeks"))]
    pub fn weeks(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.weeks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weeks", set))]
    pub fn set_weeks(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.setPositions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "setPositions"))]
    pub fn set_positions(&self) -> Vec<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.RecurrenceRule.setPositions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "setPositions", set))]
    pub fn set_set_positions(&mut self, value: &[isize]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.RecurrenceRule.hashValue`.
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

/// `Foundation.Calendar.RecurrenceRule.End`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Calendar.RecurrenceRule.End")
)]
pub struct CalendarRecurrenceRuleEnd {
    pub(crate) absent: Absent,
}

impl Clone for CalendarRecurrenceRuleEnd {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
