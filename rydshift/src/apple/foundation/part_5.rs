// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Bundle {
    /// `Foundation.Bundle.url(forResource:withExtension:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "url(forResource:withExtension:)")
    )]
    pub fn url_for_resource_with_extension(
        &self,
        name: Option<&str>,
        ext: Option<&str>,
    ) -> Option<Url> {
        let _ = (name, ext);
        match self.absent {}
    }

    /// `Foundation.Bundle.url(forResource:withExtension:subdirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "url(forResource:withExtension:subdirectory:)")
    )]
    pub fn url_for_resource_with_extension_subdirectory(
        &self,
        name: Option<&str>,
        ext: Option<&str>,
        subpath: Option<&str>,
    ) -> Option<Url> {
        let _ = (name, ext, subpath);
        match self.absent {}
    }

    /// `Foundation.Bundle.url(forResource:withExtension:subdirectory:localization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "url(forResource:withExtension:subdirectory:localization:)")
    )]
    pub fn url_for_resource_with_extension_subdirectory_localization(
        &self,
        name: Option<&str>,
        ext: Option<&str>,
        subpath: Option<&str>,
        localization_name: Option<&str>,
    ) -> Option<Url> {
        let _ = (name, ext, subpath, localization_name);
        match self.absent {}
    }

    /// `Foundation.Bundle.urls(forResourcesWithExtension:subdirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "urls(forResourcesWithExtension:subdirectory:)")
    )]
    pub fn urls_for_resources_with_extension_subdirectory(
        &self,
        ext: Option<&str>,
        subpath: Option<&str>,
    ) -> Option<Vec<Url>> {
        let _ = (ext, subpath);
        match self.absent {}
    }

    /// `Foundation.Bundle.urls(forResourcesWithExtension:subdirectory:localization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "urls(forResourcesWithExtension:subdirectory:localization:)"
        )
    )]
    pub fn urls_for_resources_with_extension_subdirectory_localization(
        &self,
        ext: Option<&str>,
        subpath: Option<&str>,
        localization_name: Option<&str>,
    ) -> Option<Vec<Url>> {
        let _ = (ext, subpath, localization_name);
        match self.absent {}
    }

    /// `Foundation.Bundle.path(forResource:ofType:inDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "path(forResource:ofType:inDirectory:)")
    )]
    pub fn path_for_resource_of_type_in_directory_str(
        platform: Platform,
        name: Option<&str>,
        ext: Option<&str>,
        bundle_path: &str,
    ) -> Option<String> {
        let _ = (name, ext, bundle_path);
        platform.never()
    }

    /// `Foundation.Bundle.paths(forResourcesOfType:inDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "paths(forResourcesOfType:inDirectory:)")
    )]
    pub fn paths_for_resources_of_type_in_directory_str(
        platform: Platform,
        ext: Option<&str>,
        bundle_path: &str,
    ) -> Vec<String> {
        let _ = (ext, bundle_path);
        platform.never()
    }

    /// `Foundation.Bundle.path(forResource:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(forResource:ofType:)"))]
    pub fn path_for_resource_of_type(
        &self,
        name: Option<&str>,
        ext: Option<&str>,
    ) -> Option<String> {
        let _ = (name, ext);
        match self.absent {}
    }

    /// `Foundation.Bundle.path(forResource:ofType:inDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "path(forResource:ofType:inDirectory:)")
    )]
    pub fn path_for_resource_of_type_in_directory_option_str(
        &self,
        name: Option<&str>,
        ext: Option<&str>,
        subpath: Option<&str>,
    ) -> Option<String> {
        let _ = (name, ext, subpath);
        match self.absent {}
    }

    /// `Foundation.Bundle.path(forResource:ofType:inDirectory:forLocalization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "path(forResource:ofType:inDirectory:forLocalization:)")
    )]
    pub fn path_for_resource_of_type_in_directory_for_localization(
        &self,
        name: Option<&str>,
        ext: Option<&str>,
        subpath: Option<&str>,
        localization_name: Option<&str>,
    ) -> Option<String> {
        let _ = (name, ext, subpath, localization_name);
        match self.absent {}
    }
}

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
