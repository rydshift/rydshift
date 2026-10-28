// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Bundle {
    /// `Foundation.Bundle.paths(forResourcesOfType:inDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "paths(forResourcesOfType:inDirectory:)")
    )]
    pub fn paths_for_resources_of_type_in_directory_option_str(
        &self,
        ext: Option<&str>,
        subpath: Option<&str>,
    ) -> Vec<String> {
        let _ = (ext, subpath);
        match self.absent {}
    }

    /// `Foundation.Bundle.paths(forResourcesOfType:inDirectory:forLocalization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "paths(forResourcesOfType:inDirectory:forLocalization:)")
    )]
    pub fn paths_for_resources_of_type_in_directory_for_localization(
        &self,
        ext: Option<&str>,
        subpath: Option<&str>,
        localization_name: Option<&str>,
    ) -> Vec<String> {
        let _ = (ext, subpath, localization_name);
        match self.absent {}
    }

    /// `Foundation.Bundle.localizedString(forKey:value:table:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forKey:value:table:)")
    )]
    pub fn localized_string_for_key_value_table(
        &self,
        key: &str,
        value: Option<&str>,
        table_name: Option<&str>,
    ) -> String {
        let _ = (key, value, table_name);
        match self.absent {}
    }

    /// `Foundation.Bundle.bundleIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundleIdentifier"))]
    pub fn bundle_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.preferredLocalizations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredLocalizations"))]
    pub fn preferred_localizations(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.localizations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizations"))]
    pub fn localizations(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.developmentLocalization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "developmentLocalization"))]
    pub fn development_localization(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.preferredLocalizations(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredLocalizations(from:)")
    )]
    pub fn preferred_localizations_from(
        platform: Platform,
        localizations_array: &[&str],
    ) -> Vec<String> {
        let _ = localizations_array;
        platform.never()
    }

    /// `Foundation.Bundle.preferredLocalizations(from:forPreferences:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredLocalizations(from:forPreferences:)")
    )]
    pub fn preferred_localizations_from_for_preferences(
        platform: Platform,
        localizations_array: &[&str],
        preferences_array: Option<&[&str]>,
    ) -> Vec<String> {
        let _ = (localizations_array, preferences_array);
        platform.never()
    }

    /// `Foundation.Bundle.executableArchitectures`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "executableArchitectures"))]
    pub fn executable_architectures(&self) -> Option<Vec<NsNumber>> {
        match self.absent {}
    }
}

impl Bundle {
    /// `Foundation.Bundle.didLoadNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didLoadNotification")
    )]
    pub fn did_load_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.Bundle.preservationPriority(forTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "preservationPriority(forTag:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn preservation_priority(&self, tag: &str) -> f64 {
        let _ = tag;
        match self.absent {}
    }

    /// `Foundation.Bundle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Bundle {
        platform.never()
    }
}

/// `Foundation.ByteCountFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.ByteCountFormatStyle")
)]
pub struct ByteCountFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for ByteCountFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ByteCountFormatStyle {
    /// `Foundation.ByteCountFormatStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> ByteCountFormatStyleStyle {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: ByteCountFormatStyleStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits"))]
    pub fn allowed_units(&self) -> ByteCountFormatStyleUnits {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits", set))]
    pub fn set_allowed_units(&mut self, value: &ByteCountFormatStyleUnits) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.spellsOutZero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellsOutZero"))]
    pub fn spells_out_zero(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.spellsOutZero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellsOutZero", set))]
    pub fn set_spells_out_zero(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.includesActualByteCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesActualByteCount"))]
    pub fn includes_actual_byte_count(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.includesActualByteCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesActualByteCount", set)
    )]
    pub fn set_includes_actual_byte_count(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }
}
