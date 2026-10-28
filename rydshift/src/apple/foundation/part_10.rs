// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Bundle {
    /// `Foundation.Bundle.bundlePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundlePath"))]
    pub fn bundle_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Bundle.resourcePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourcePath"))]
    pub fn resource_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.executablePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "executablePath"))]
    pub fn executable_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.path(forAuxiliaryExecutable:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "path(forAuxiliaryExecutable:)")
    )]
    pub fn path_for_auxiliary_executable(&self, executable_name: &str) -> Option<String> {
        let _ = executable_name;
        match self.absent {}
    }

    /// `Foundation.Bundle.privateFrameworksPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "privateFrameworksPath"))]
    pub fn private_frameworks_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.sharedFrameworksPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharedFrameworksPath"))]
    pub fn shared_frameworks_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.sharedSupportPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharedSupportPath"))]
    pub fn shared_support_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.builtInPlugInsPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "builtInPlugInsPath"))]
    pub fn built_in_plug_ins_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Bundle.url(forResource:withExtension:subdirectory:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "url(forResource:withExtension:subdirectory:in:)")
    )]
    pub fn url_for_resource_with_extension_subdirectory_in(
        platform: Platform,
        name: Option<&str>,
        ext: Option<&str>,
        subpath: Option<&str>,
        bundle_url: &Url,
    ) -> Option<Url> {
        let _ = (name, ext, subpath, bundle_url);
        platform.never()
    }

    /// `Foundation.Bundle.urls(forResourcesWithExtension:subdirectory:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "urls(forResourcesWithExtension:subdirectory:in:)")
    )]
    pub fn urls_for_resources_with_extension_subdirectory_in(
        platform: Platform,
        ext: Option<&str>,
        subpath: Option<&str>,
        bundle_url: &Url,
    ) -> Option<Vec<Url>> {
        let _ = (ext, subpath, bundle_url);
        platform.never()
    }
}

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
