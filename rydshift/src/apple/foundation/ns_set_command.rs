// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSetCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSSetCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsSetCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsSetCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSetCommand {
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

    /// The value, where `object` is a `Foundation.NSSetCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSetCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSetCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSetCommand {
    /// `Foundation.NSSetCommand.setReceiversSpecifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setReceiversSpecifier(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_receivers_specifier(&self, receivers_ref: Option<&NsScriptObjectSpecifier>) {
        let _ = receivers_ref;
        match self.absent {}
    }

    /// `Foundation.NSSetCommand.keySpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "keySpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn key_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// `Foundation.NSSetCommand.init(commandDescription:)`.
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
    ) -> NsSetCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSSetCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsSetCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSSetCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsSetCommand {
        platform.never()
    }
}

/// `Foundation.NSSortDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSSortDescriptor"))]
pub struct NsSortDescriptor {
    pub(crate) absent: Absent,
}

impl Clone for NsSortDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSortDescriptor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSSortDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSortDescriptor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSortDescriptor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSortDescriptor {
    /// `Foundation.NSSortDescriptor.init(key:ascending:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(key:ascending:)"))]
    pub fn with_key_ascending(
        platform: Platform,
        key: Option<&str>,
        ascending: bool,
    ) -> NsSortDescriptor {
        let _ = (key, ascending);
        platform.never()
    }

    /// `Foundation.NSSortDescriptor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsSortDescriptor> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSSortDescriptor.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.ascending`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascending"))]
    pub fn ascending(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.allowEvaluation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowEvaluation()"))]
    pub fn allow_evaluation(&self) {
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.compare(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:to:)"))]
    pub fn compare(&self, object_1: &NsObject, object_2: &NsObject) -> ComparisonResult {
        let _ = (object_1, object_2);
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSortDescriptor {
        platform.never()
    }

    /// `Foundation.NSSortDescriptor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSSortOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSSortOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSortOptions(pub usize);

impl std::ops::BitOr for NsSortOptions {
    type Output = NsSortOptions;

    fn bitor(self, other: NsSortOptions) -> NsSortOptions {
        NsSortOptions(self.0 | other.0)
    }
}
