// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl BlockOperation {
    /// `Foundation.BlockOperation.init(block:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(block:)", callback = "hopped")
    )]
    pub fn with_block(platform: Platform, block: Box<dyn FnMut()>) -> BlockOperation {
        let _ = block;
        platform.never()
    }

    /// `Foundation.BlockOperation.addExecutionBlock(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addExecutionBlock(_:)", callback = "hopped")
    )]
    pub fn add_execution_block(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `Foundation.BlockOperation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BlockOperation {
        platform.never()
    }
}

/// `Foundation.Bundle`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Bundle"))]
pub struct Bundle {
    pub(crate) absent: Absent,
}

impl Clone for Bundle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Bundle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Bundle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Bundle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Bundle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Bundle {
    /// `Foundation.Bundle.localizedString(forKey:value:table:localizations:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "localizedString(forKey:value:table:localizations:)",
            available = "macOS 15.4, iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn localized_string_for_key_value_table_localizations(
        &self,
        since: SinceMacos15_4Ios18_4Catalyst18_4,
        key: &str,
        value: Option<&str>,
        table_name: Option<&str>,
        localizations: &[&LocaleLanguage],
    ) -> String {
        let _ = (since, key, value, table_name, localizations);
        match self.absent {}
    }

    /// `Foundation.Bundle.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(platform: Platform) -> Bundle {
        platform.never()
    }

    /// `Foundation.Bundle.init(path:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(path:)"))]
    pub fn with_path(platform: Platform, path: &str) -> Option<Bundle> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.Bundle.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> Option<Bundle> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.Bundle.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> Option<Bundle> {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Bundle.allBundles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allBundles"))]
    pub fn all_bundles(platform: Platform) -> Vec<Bundle> {
        platform.never()
    }

    /// `Foundation.Bundle.allFrameworks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allFrameworks"))]
    pub fn all_frameworks(platform: Platform) -> Vec<Bundle> {
        platform.never()
    }

    /// `Foundation.Bundle.load()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "load()"))]
    pub fn load(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Bundle.isLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLoaded"))]
    pub fn is_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Bundle.unload()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unload()"))]
    pub fn unload(&self) -> bool {
        match self.absent {}
    }
}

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
