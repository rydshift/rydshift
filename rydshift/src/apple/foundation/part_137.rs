// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFileVersion {
    /// `Foundation.NSFileVersion.isConflict`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isConflict"))]
    pub fn is_conflict(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.isResolved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResolved"))]
    pub fn is_resolved(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSFileVersion.isResolved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResolved", set))]
    pub fn set_is_resolved(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.isDiscardable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDiscardable", available = "macOS 15.0")
    )]
    pub fn is_discardable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSFileVersion.isDiscardable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDiscardable", set, available = "macOS 15.0")
    )]
    pub fn set_is_discardable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.hasLocalContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasLocalContents"))]
    pub fn has_local_contents(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.hasThumbnail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasThumbnail"))]
    pub fn has_thumbnail(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.replaceItem(at:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceItem(at:options:)", throws)
    )]
    pub fn replace_item(
        &self,
        url: &Url,
        options: NsFileVersionReplacingOptions,
    ) -> Result<Url, Error> {
        let _ = (url, options);
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.remove()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove()", throws))]
    pub fn remove(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.removeOtherVersionsOfItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "removeOtherVersionsOfItem(at:)", throws)
    )]
    pub fn remove_other_versions_of_item(platform: Platform, url: &Url) -> Result<(), Error> {
        let _ = url;
        platform.never()
    }
}

impl NsFileVersion {
    /// `Foundation.NSFileVersion.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileVersion {
        platform.never()
    }
}

/// `Foundation.NSFileVersion.AddingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileVersion.AddingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileVersionAddingOptions(pub usize);

impl NsFileVersionAddingOptions {
    /// `Foundation.NSFileVersion.AddingOptions.byMoving`.
    pub const BY_MOVING: NsFileVersionAddingOptions = NsFileVersionAddingOptions(1);
}

impl std::ops::BitOr for NsFileVersionAddingOptions {
    type Output = NsFileVersionAddingOptions;

    fn bitor(self, other: NsFileVersionAddingOptions) -> NsFileVersionAddingOptions {
        NsFileVersionAddingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSFileVersion.ReplacingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileVersion.ReplacingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileVersionReplacingOptions(pub usize);

impl NsFileVersionReplacingOptions {
    /// `Foundation.NSFileVersion.ReplacingOptions.byMoving`.
    pub const BY_MOVING: NsFileVersionReplacingOptions = NsFileVersionReplacingOptions(1);
}

impl std::ops::BitOr for NsFileVersionReplacingOptions {
    type Output = NsFileVersionReplacingOptions;

    fn bitor(self, other: NsFileVersionReplacingOptions) -> NsFileVersionReplacingOptions {
        NsFileVersionReplacingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSGetCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSGetCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsGetCommand {
    absent: Absent,
}

impl Clone for NsGetCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGetCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSGetCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGetCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGetCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGetCommand {
    /// `Foundation.NSGetCommand.init(commandDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(commandDescription:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_command_description(
        platform: Platform,
        command_def: &NsScriptCommandDescription,
    ) -> NsGetCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSGetCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsGetCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSGetCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsGetCommand {
        platform.never()
    }
}
