// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponentsFormatStyleField {
    /// `Foundation.Date.ComponentsFormatStyle.Field.year`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "year"))]
    pub fn year(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.month`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "month"))]
    pub fn month(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.week`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "week"))]
    pub fn week(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.day`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "day"))]
    pub fn day(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.hour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hour"))]
    pub fn hour(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.minute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minute"))]
    pub fn minute(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.second`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "second"))]
    pub fn second(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.ComponentsFormatStyle.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.ComponentsFormatStyle.Style")
)]
pub struct DateComponentsFormatStyleStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateComponentsFormatStyleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateComponentsFormatStyleStyle {
    /// `Foundation.Date.ComponentsFormatStyle.Style.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.condensedAbbreviated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "condensedAbbreviated")
    )]
    pub fn condensed_abbreviated(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.spellOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spellOut"))]
    pub fn spell_out(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.DateComponentsFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.DateComponentsFormatter")
)]
pub struct DateComponentsFormatter {
    pub(crate) absent: Absent,
}

impl Clone for DateComponentsFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateComponentsFormatter {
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

    /// The value, where `object` is a `Foundation.DateComponentsFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<DateComponentsFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &DateComponentsFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
