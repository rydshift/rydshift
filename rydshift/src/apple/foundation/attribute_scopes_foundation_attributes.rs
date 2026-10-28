// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.AttributeScopes.FoundationAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeScopes.FoundationAttributes")
)]
pub struct AttributeScopesFoundationAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesFoundationAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesFoundationAttributes {
    /// `Foundation.AttributeScopes.FoundationAttributes.numberFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormat"))]
    pub fn number_format(&self) -> AttributeScopesFoundationAttributesNumberFormatAttributes {
        match self.absent {}
    }

    /// `Foundation.AttributeScopes.FoundationAttributes.measurement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurement"))]
    pub fn measurement(&self) -> AttributeScopesFoundationAttributesMeasurementAttribute {
        match self.absent {}
    }

    /// `Foundation.AttributeScopes.FoundationAttributes.localizedStringArgumentAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedStringArgumentAttributes")
    )]
    pub fn localized_string_argument_attributes(
        &self,
    ) -> AttributeScopesFoundationAttributesLocalizedStringArgumentAttributes {
        match self.absent {}
    }
}

/// `Foundation.AttributeScopes.FoundationAttributes.ByteCountAttribute.Unit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.ByteCountAttribute.Unit"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesByteCountAttributeUnit {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byte"))]
    Byte,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "kb"))]
    Kb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mb"))]
    Mb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gb"))]
    Gb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tb"))]
    Tb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pb"))]
    Pb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "eb"))]
    Eb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zb"))]
    Zb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yb"))]
    Yb,
}

/// `Foundation.AttributeScopes.FoundationAttributes.DateFieldAttribute.Field`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.DateFieldAttribute.Field"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesDateFieldAttributeField {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "era"))]
    Era,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "year"))]
    Year,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "relatedGregorianYear"))]
    RelatedGregorianYear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "quarter"))]
    Quarter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "month"))]
    Month,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "weekOfYear"))]
    WeekOfYear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "weekOfMonth"))]
    WeekOfMonth,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "weekday"))]
    Weekday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "weekdayOrdinal"))]
    WeekdayOrdinal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "day"))]
    Day,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dayOfYear"))]
    DayOfYear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "amPM"))]
    AmPm,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hour"))]
    Hour,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minute"))]
    Minute,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "second"))]
    Second,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "secondFraction"))]
    SecondFraction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "timeZone"))]
    TimeZone,
}

/// `Foundation.AttributeScopes.FoundationAttributes.DurationFieldAttribute.Field`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "Foundation.AttributeScopes.FoundationAttributes.DurationFieldAttribute.Field"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributeScopesFoundationAttributesDurationFieldAttributeField {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "weeks"))]
    Weeks,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "days"))]
    Days,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hours"))]
    Hours,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minutes"))]
    Minutes,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "seconds"))]
    Seconds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "microseconds"))]
    Microseconds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "milliseconds"))]
    Milliseconds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nanoseconds"))]
    Nanoseconds,
}

/// `Foundation.AttributeScopes.FoundationAttributes.LocalizedNumberFormatAttribute.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.AttributeScopes.FoundationAttributes.LocalizedNumberFormatAttribute.Value"
    )
)]
pub struct AttributeScopesFoundationAttributesLocalizedNumberFormatAttributeValue {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesFoundationAttributesLocalizedNumberFormatAttributeValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesFoundationAttributesLocalizedNumberFormatAttributeValue {
    /// `Foundation.AttributeScopes.FoundationAttributes.LocalizedNumberFormatAttribute.Value.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(
        platform: Platform,
    ) -> AttributeScopesFoundationAttributesLocalizedNumberFormatAttributeValue {
        platform.never()
    }

    /// `Foundation.AttributeScopes.FoundationAttributes.LocalizedNumberFormatAttribute.Value.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes"
    )
)]
pub struct AttributeScopesFoundationAttributesLocalizedStringArgumentAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesFoundationAttributesLocalizedStringArgumentAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.AttributeScopes.FoundationAttributes.MeasurementAttribute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.AttributeScopes.FoundationAttributes.MeasurementAttribute"
    )
)]
pub struct AttributeScopesFoundationAttributesMeasurementAttribute {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesFoundationAttributesMeasurementAttribute {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesFoundationAttributesMeasurementAttribute {
    /// `Foundation.AttributeScopes.FoundationAttributes.MeasurementAttribute.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }
}
