// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Locale {
    /// `Foundation.Locale.canonicalLanguageIdentifier(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canonicalLanguageIdentifier(from:)")
    )]
    pub fn canonical_language_identifier(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }

    /// `Foundation.Locale.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.identifier(fromWindowsLocaleCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "identifier(fromWindowsLocaleCode:)")
    )]
    pub fn identifier_from_windows_locale_code(platform: Platform, code: isize) -> Option<String> {
        let _ = code;
        platform.never()
    }

    /// `Foundation.Locale.windowsLocaleCode(fromIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "windowsLocaleCode(fromIdentifier:)")
    )]
    pub fn windows_locale_code(platform: Platform, identifier: &str) -> Option<isize> {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.identifier(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "identifier(_:from:)"))]
    pub fn identifier_from(
        platform: Platform,
        type_: LocaleIdentifierType,
        string: &str,
    ) -> String {
        let _ = (type_, string);
        platform.never()
    }

    /// `Foundation.Locale.availableIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableIdentifiers")
    )]
    pub fn available_identifiers(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.Locale.commonISOCurrencyCodes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "commonISOCurrencyCodes")
    )]
    pub fn common_iso_currency_codes(platform: Platform) -> Vec<String> {
        platform.never()
    }
}

/// `Foundation.Locale.Collation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Collation")
)]
pub struct LocaleCollation {
    pub(crate) absent: Absent,
}

impl Clone for LocaleCollation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleCollation {
    /// `Foundation.Locale.Collation.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleCollation {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Collation.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Collation.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Collation.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Collation.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleCollation {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Collation.searchRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "searchRules"))]
    pub fn search_rules(platform: Platform) -> LocaleCollation {
        platform.never()
    }

    /// `Foundation.Locale.Collation.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> LocaleCollation {
        platform.never()
    }

    /// `Foundation.Locale.Collation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Collation.availableCollations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableCollations")
    )]
    pub fn available_collations(platform: Platform) -> Vec<LocaleCollation> {
        platform.never()
    }

    /// `Foundation.Locale.Collation.availableCollations(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "availableCollations(for:)")
    )]
    pub fn available_collations_for(
        platform: Platform,
        language: &LocaleLanguage,
    ) -> Vec<LocaleCollation> {
        let _ = language;
        platform.never()
    }
}

/// `Foundation.Locale.Components`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Components")
)]
pub struct LocaleComponents {
    pub(crate) absent: Absent,
}

impl Clone for LocaleComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
