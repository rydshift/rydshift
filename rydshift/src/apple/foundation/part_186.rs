// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOrthography {
    /// `Foundation.NSOrthography.dominantScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dominantScript"))]
    pub fn dominant_script(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsOrthography> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSOrthography.languages(forScript:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "languages(forScript:)"))]
    pub fn languages(&self, script: &str) -> Option<Vec<String>> {
        let _ = script;
        match self.absent {}
    }

    /// `Foundation.NSOrthography.dominantLanguage(forScript:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dominantLanguage(forScript:)")
    )]
    pub fn dominant_language_for_script(&self, script: &str) -> Option<String> {
        let _ = script;
        match self.absent {}
    }

    /// `Foundation.NSOrthography.dominantLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dominantLanguage"))]
    pub fn dominant_language(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.allScripts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allScripts"))]
    pub fn all_scripts(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.allLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allLanguages"))]
    pub fn all_languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.defaultOrthography(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultOrthography(forLanguage:)")
    )]
    pub fn default_orthography(platform: Platform, language: &str) -> NsOrthography {
        let _ = language;
        platform.never()
    }

    /// `Foundation.NSOrthography.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsOrthography {
        platform.never()
    }
}

/// `Foundation.NSPersonNameComponents`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSPersonNameComponents")
)]
pub struct NsPersonNameComponents {
    pub(crate) absent: Absent,
}

impl Clone for NsPersonNameComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPersonNameComponents {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPersonNameComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPersonNameComponents> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPersonNameComponents) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPersonNameComponents {
    /// `Foundation.NSPersonNameComponents.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "namePrefix"))]
    pub fn name_prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "namePrefix", set))]
    pub fn set_name_prefix(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "givenName"))]
    pub fn given_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "givenName", set))]
    pub fn set_given_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "middleName"))]
    pub fn middle_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "middleName", set))]
    pub fn set_middle_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName"))]
    pub fn family_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName", set))]
    pub fn set_family_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.nameSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameSuffix"))]
    pub fn name_suffix(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.nameSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameSuffix", set))]
    pub fn set_name_suffix(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsPersonNameComponents {
    /// `Foundation.NSPersonNameComponents.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nickname"))]
    pub fn nickname(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nickname", set))]
    pub fn set_nickname(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.phoneticRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phoneticRepresentation"))]
    pub fn phonetic_representation(&self) -> Option<PersonNameComponents> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.phoneticRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "phoneticRepresentation", set)
    )]
    pub fn set_phonetic_representation(&self, value: Option<&PersonNameComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsPersonNameComponents> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSPersonNameComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPersonNameComponents {
        platform.never()
    }
}
