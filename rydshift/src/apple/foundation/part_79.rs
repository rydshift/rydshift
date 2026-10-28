// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LengthFormatter {
    /// `Foundation.LengthFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter"))]
    pub fn number_formatter(&self) -> Option<NumberFormatter> {
        match self.absent {}
    }

    /// Sets `Foundation.LengthFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter", set))]
    pub fn set_number_formatter(&self, value: Option<&NumberFormatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.LengthFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle"))]
    pub fn unit_style(&self) -> FormatterUnitStyle {
        match self.absent {}
    }

    /// Sets `Foundation.LengthFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle", set))]
    pub fn set_unit_style(&self, value: FormatterUnitStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.LengthFormatter.isForPersonHeightUse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForPersonHeightUse"))]
    pub fn is_for_person_height_use(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.LengthFormatter.isForPersonHeightUse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForPersonHeightUse", set))]
    pub fn set_is_for_person_height_use(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.LengthFormatter.string(fromValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromValue:unit:)"))]
    pub fn string_from_value_unit(&self, value: f64, unit: LengthFormatterUnit) -> String {
        let _ = (value, unit);
        match self.absent {}
    }

    /// `Foundation.LengthFormatter.string(fromMeters:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromMeters:)"))]
    pub fn string_from_meters(&self, number_in_meters: f64) -> String {
        let _ = number_in_meters;
        match self.absent {}
    }

    /// `Foundation.LengthFormatter.unitString(fromValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unitString(fromValue:unit:)"))]
    pub fn unit_string(&self, value: f64, unit: LengthFormatterUnit) -> String {
        let _ = (value, unit);
        match self.absent {}
    }

    /// `Foundation.LengthFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<LengthFormatter> {
        let _ = coder;
        platform.never()
    }
}

impl LengthFormatter {
    /// `Foundation.LengthFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LengthFormatter {
        platform.never()
    }
}

/// `Foundation.LengthFormatter.Unit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.LengthFormatter.Unit")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LengthFormatterUnit(pub isize);

impl LengthFormatterUnit {
    /// `Foundation.LengthFormatter.Unit.millimeter`.
    pub const MILLIMETER: LengthFormatterUnit = LengthFormatterUnit(8);

    /// `Foundation.LengthFormatter.Unit.centimeter`.
    pub const CENTIMETER: LengthFormatterUnit = LengthFormatterUnit(9);

    /// `Foundation.LengthFormatter.Unit.meter`.
    pub const METER: LengthFormatterUnit = LengthFormatterUnit(11);

    /// `Foundation.LengthFormatter.Unit.kilometer`.
    pub const KILOMETER: LengthFormatterUnit = LengthFormatterUnit(14);

    /// `Foundation.LengthFormatter.Unit.inch`.
    pub const INCH: LengthFormatterUnit = LengthFormatterUnit(1281);

    /// `Foundation.LengthFormatter.Unit.foot`.
    pub const FOOT: LengthFormatterUnit = LengthFormatterUnit(1282);

    /// `Foundation.LengthFormatter.Unit.yard`.
    pub const YARD: LengthFormatterUnit = LengthFormatterUnit(1283);

    /// `Foundation.LengthFormatter.Unit.mile`.
    pub const MILE: LengthFormatterUnit = LengthFormatterUnit(1284);
}

/// `Foundation.ListFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ListFormatter"))]
pub struct ListFormatter {
    pub(crate) absent: Absent,
}

impl Clone for ListFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ListFormatter {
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

    /// The value, where `object` is a `Foundation.ListFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<ListFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ListFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl ListFormatter {
    /// `Foundation.ListFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.ListFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.itemFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemFormatter"))]
    pub fn item_formatter(&self) -> Option<Formatter> {
        match self.absent {}
    }

    /// Sets `Foundation.ListFormatter.itemFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemFormatter", set))]
    pub fn set_item_formatter(&self, value: Option<&Formatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.localizedString(byJoining:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(byJoining:)")
    )]
    pub fn localized_string(platform: Platform, strings: &[&str]) -> String {
        let _ = strings;
        platform.never()
    }

    /// `Foundation.ListFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from(&self, items: &[&NsObject]) -> Option<String> {
        let _ = items;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.string(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(for:)"))]
    pub fn string_for(&self, obj: Option<&NsObject>) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<ListFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.ListFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ListFormatter {
        platform.never()
    }
}
