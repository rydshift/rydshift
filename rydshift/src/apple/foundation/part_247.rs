// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PersonNameComponents {
    /// `Foundation.PersonNameComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PersonNameComponents {
        platform.never()
    }

    /// `Foundation.PersonNameComponents.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "namePrefix"))]
    pub fn name_prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "namePrefix", set))]
    pub fn set_name_prefix(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "givenName"))]
    pub fn given_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "givenName", set))]
    pub fn set_given_name(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "middleName"))]
    pub fn middle_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "middleName", set))]
    pub fn set_middle_name(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName"))]
    pub fn family_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName", set))]
    pub fn set_family_name(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.nameSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameSuffix"))]
    pub fn name_suffix(&self) -> Option<String> {
        match self.absent {}
    }
}

impl PersonNameComponents {
    /// Sets `Foundation.PersonNameComponents.nameSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameSuffix", set))]
    pub fn set_name_suffix(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nickname"))]
    pub fn nickname(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nickname", set))]
    pub fn set_nickname(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.phoneticRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phoneticRepresentation"))]
    pub fn phonetic_representation(&self) -> Option<PersonNameComponents> {
        match self.absent {}
    }

    /// Sets `Foundation.PersonNameComponents.phoneticRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "phoneticRepresentation", set)
    )]
    pub fn set_phonetic_representation(&mut self, value: Option<&PersonNameComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.formatted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted()"))]
    pub fn formatted(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PersonNameComponents.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", throws))]
    pub fn new_str(platform: Platform, value: &str) -> Result<PersonNameComponents, Error> {
        let _ = value;
        platform.never()
    }
}

/// `Foundation.PersonNameComponents.AttributedStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PersonNameComponents.AttributedStyle")
)]
pub struct PersonNameComponentsAttributedStyle {
    pub(crate) absent: Absent,
}

impl Clone for PersonNameComponentsAttributedStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
