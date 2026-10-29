// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl PersonNameComponentsFormatter {
    /// `Foundation.PersonNameComponentsFormatter.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> PersonNameComponentsFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponentsFormatter.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: PersonNameComponentsFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponentsFormatter.isPhonetic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPhonetic"))]
    pub fn is_phonetic(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponentsFormatter.isPhonetic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPhonetic", set))]
    pub fn set_is_phonetic(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponentsFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponentsFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponentsFormatter.localizedString(from:style:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(from:style:options:)")
    )]
    pub fn localized_string(
        platform: Platform,
        components: &PersonNameComponents,
        name_format_style: PersonNameComponentsFormatterStyle,
        name_options: PersonNameComponentsFormatterOptions,
    ) -> String {
        let _ = (components, name_format_style, name_options);
        platform.never()
    }

    /// `Foundation.PersonNameComponentsFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string(&self, components: &PersonNameComponents) -> String {
        let _ = components;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponentsFormatter.annotatedString(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "annotatedString(from:)"))]
    pub fn annotated_string(&self, components: &PersonNameComponents) -> NsAttributedString {
        let _ = components;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponentsFormatter.personNameComponents(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "personNameComponents(from:)"))]
    pub fn person_name_components(&self, string: &str) -> Option<PersonNameComponents> {
        let _ = string;
        match self.absent {}
    }
}

impl PersonNameComponentsFormatter {
    /// `Foundation.PersonNameComponentsFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        platform: Platform,
        coder: &NsCoder,
    ) -> Option<PersonNameComponentsFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.PersonNameComponentsFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PersonNameComponentsFormatter {
        platform.never()
    }
}

/// `Foundation.PersonNameComponentsFormatter.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.PersonNameComponentsFormatter.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PersonNameComponentsFormatterOptions(pub usize);

impl std::ops::BitOr for PersonNameComponentsFormatterOptions {
    type Output = PersonNameComponentsFormatterOptions;

    fn bitor(
        self,
        other: PersonNameComponentsFormatterOptions,
    ) -> PersonNameComponentsFormatterOptions {
        PersonNameComponentsFormatterOptions(self.0 | other.0)
    }
}

impl PersonNameComponentsFormatterOptions {
    /// `Foundation.PersonNameComponentsFormatter.Options.phonetic`.
    pub const PHONETIC: PersonNameComponentsFormatterOptions =
        PersonNameComponentsFormatterOptions(2);
}

/// `Foundation.PersonNameComponentsFormatter.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.PersonNameComponentsFormatter.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PersonNameComponentsFormatterStyle(pub isize);

impl PersonNameComponentsFormatterStyle {
    /// `Foundation.PersonNameComponentsFormatter.Style.default`.
    pub const DEFAULT: PersonNameComponentsFormatterStyle = PersonNameComponentsFormatterStyle(0);

    /// `Foundation.PersonNameComponentsFormatter.Style.short`.
    pub const SHORT: PersonNameComponentsFormatterStyle = PersonNameComponentsFormatterStyle(1);

    /// `Foundation.PersonNameComponentsFormatter.Style.medium`.
    pub const MEDIUM: PersonNameComponentsFormatterStyle = PersonNameComponentsFormatterStyle(2);

    /// `Foundation.PersonNameComponentsFormatter.Style.long`.
    pub const LONG: PersonNameComponentsFormatterStyle = PersonNameComponentsFormatterStyle(3);

    /// `Foundation.PersonNameComponentsFormatter.Style.abbreviated`.
    pub const ABBREVIATED: PersonNameComponentsFormatterStyle =
        PersonNameComponentsFormatterStyle(4);
}
