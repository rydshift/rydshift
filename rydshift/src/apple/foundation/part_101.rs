// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleVariant {
    /// `Foundation.Locale.Variant.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleVariant {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Variant.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Variant.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Variant.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Variant.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleVariant {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Variant.posix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "posix"))]
    pub fn posix(platform: Platform) -> LocaleVariant {
        platform.never()
    }

    /// `Foundation.Locale.Variant.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Locale.Weekday`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.Locale.Weekday"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LocaleWeekday {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sunday"))]
    Sunday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "monday"))]
    Monday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tuesday"))]
    Tuesday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "wednesday"))]
    Wednesday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thursday"))]
    Thursday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "friday"))]
    Friday,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saturday"))]
    Saturday,
}

/// `Foundation.LocalizedStringResource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.LocalizedStringResource")
)]
pub struct LocalizedStringResource {
    pub(crate) absent: Absent,
}

impl Clone for LocalizedStringResource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocalizedStringResource {
    /// `Foundation.LocalizedStringResource.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.LocalizedStringResource.table`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "table"))]
    pub fn table(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.LocalizedStringResource.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.LocalizedStringResource.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.LocalizedStringResource.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocalizedStringResource {
        let _ = value;
        platform.never()
    }

    /// `Foundation.LocalizedStringResource.localizedStringResource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedStringResource"))]
    pub fn localized_string_resource(&self) -> LocalizedStringResource {
        match self.absent {}
    }
}

/// `Foundation.MachError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.MachError"))]
pub struct MachError {
    pub(crate) absent: Absent,
}

impl Clone for MachError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MachError {
    /// `Foundation.MachError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.MachError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.MachError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.MassFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.MassFormatter"))]
pub struct MassFormatter {
    pub(crate) absent: Absent,
}

impl Clone for MassFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MassFormatter {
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

    /// The value, where `object` is a `Foundation.MassFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<MassFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &MassFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
