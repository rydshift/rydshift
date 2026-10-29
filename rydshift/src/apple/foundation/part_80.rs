// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl Locale {
    /// `Foundation.Locale.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.Locale.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.Locale.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> Locale {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.init(components:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(components:)"))]
    pub fn with_components(platform: Platform, components: &LocaleComponents) -> Locale {
        let _ = components;
        platform.never()
    }

    /// `Foundation.Locale.init(languageComponents:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(languageComponents:)"))]
    pub fn with_language_components(
        platform: Platform,
        language_components: &LocaleLanguageComponents,
    ) -> Locale {
        let _ = language_components;
        platform.never()
    }

    /// `Foundation.Locale.init(languageCode:script:languageRegion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:languageRegion:)")
    )]
    pub fn with_language_code_script_language_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        language_region: Option<&LocaleRegion>,
    ) -> Locale {
        let _ = (language_code, script, language_region);
        platform.never()
    }

    /// `Foundation.Locale.localizedString(forIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forIdentifier:)")
    )]
    pub fn localized_string_for_identifier(&self, identifier: &str) -> Option<String> {
        let _ = identifier;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forLanguageCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forLanguageCode:)")
    )]
    pub fn localized_string_for_language_code(&self, language_code: &str) -> Option<String> {
        let _ = language_code;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forRegionCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forRegionCode:)")
    )]
    pub fn localized_string_for_region_code(&self, region_code: &str) -> Option<String> {
        let _ = region_code;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forScriptCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forScriptCode:)")
    )]
    pub fn localized_string_for_script_code(&self, script_code: &str) -> Option<String> {
        let _ = script_code;
        match self.absent {}
    }
}
