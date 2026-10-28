// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.Locale`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Locale"))]
pub struct Locale {
    pub(crate) absent: Absent,
}

impl Clone for Locale {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
