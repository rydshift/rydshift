// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Bundle {
    /// `Foundation.Bundle.preflight()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preflight()", throws))]
    pub fn preflight(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `Foundation.Bundle.loadAndReturnError()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "loadAndReturnError()", throws)
    )]
    pub fn load_and_return_error(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `Foundation.Bundle.bundleURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundleURL"))]
    pub fn bundle_url(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.Bundle.resourceURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourceURL"))]
    pub fn resource_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.Bundle.executableURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "executableURL"))]
    pub fn executable_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.Bundle.url(forAuxiliaryExecutable:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "url(forAuxiliaryExecutable:)")
    )]
    pub fn url_for_auxiliary_executable(&self, executable_name: &str) -> Option<Url> {
        let _ = executable_name;
        match self.absent {}
    }

    /// `Foundation.Bundle.privateFrameworksURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "privateFrameworksURL"))]
    pub fn private_frameworks_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.Bundle.sharedFrameworksURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharedFrameworksURL"))]
    pub fn shared_frameworks_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.Bundle.sharedSupportURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharedSupportURL"))]
    pub fn shared_support_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.Bundle.builtInPlugInsURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "builtInPlugInsURL"))]
    pub fn built_in_plug_ins_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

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
