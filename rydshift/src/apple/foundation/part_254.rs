// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PersonNameComponentsAttributedStyle {
    /// `Foundation.PersonNameComponents.AttributedStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> PersonNameComponentsFormatStyleStyle {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.AttributedStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: PersonNameComponentsFormatStyleStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.AttributedStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.AttributedStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.AttributedStyle.init(style:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:locale:)"))]
    pub fn with_style_locale(
        platform: Platform,
        style: PersonNameComponentsFormatStyleStyle,
        locale: &Locale,
    ) -> PersonNameComponentsAttributedStyle {
        let _ = (style, locale);
        platform.never()
    }

    /// `Foundation.PersonNameComponents.AttributedStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &PersonNameComponents) -> AttributedString {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.AttributedStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> PersonNameComponentsAttributedStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.AttributedStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PersonNameComponents.FormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PersonNameComponents.FormatStyle")
)]
pub struct PersonNameComponentsFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for PersonNameComponentsFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PersonNameComponentsFormatStyle {
    /// `Foundation.PersonNameComponents.FormatStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> PersonNameComponentsFormatStyleStyle {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.FormatStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: PersonNameComponentsFormatStyleStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.FormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.FormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.FormatStyle.attributed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributed"))]
    pub fn attributed(&self) -> PersonNameComponentsAttributedStyle {
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.FormatStyle.init(style:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:locale:)"))]
    pub fn with_style_locale(
        platform: Platform,
        style: PersonNameComponentsFormatStyleStyle,
        locale: &Locale,
    ) -> PersonNameComponentsFormatStyle {
        let _ = (style, locale);
        platform.never()
    }

    /// `Foundation.PersonNameComponents.FormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> PersonNameComponentsFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.FormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &PersonNameComponents) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.FormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.FormatStyle.parseStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parseStrategy"))]
    pub fn parse_strategy(&self) -> PersonNameComponentsParseStrategy {
        match self.absent {}
    }
}

/// `Foundation.PersonNameComponents.FormatStyle.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.PersonNameComponents.FormatStyle.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PersonNameComponentsFormatStyleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "short"))]
    Short,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "long"))]
    Long,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "abbreviated"))]
    Abbreviated,
}

/// `Foundation.PersonNameComponentsFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.PersonNameComponentsFormatter")
)]
pub struct PersonNameComponentsFormatter {
    pub(crate) absent: Absent,
}

impl Clone for PersonNameComponentsFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PersonNameComponentsFormatter {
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

    /// The value, where `object` is a `Foundation.PersonNameComponentsFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<PersonNameComponentsFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &PersonNameComponentsFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
