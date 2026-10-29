// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSCountedSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSCountedSet"))]
pub struct NsCountedSet {
    pub(crate) absent: Absent,
}

impl Clone for NsCountedSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCountedSet {
    /// The value as a `Foundation.NSMutableSet`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_mutable_set(&self) -> NsMutableSet {
        match self.absent {}
    }

    /// The value as a `Foundation.NSSet`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_set(&self) -> NsSet {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCountedSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCountedSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCountedSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCountedSet {
    /// `Foundation.NSCountedSet.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, num_items: isize) -> NsCountedSet {
        let _ = num_items;
        platform.never()
    }

    /// `Foundation.NSCountedSet.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, array: &[&NsObject]) -> NsCountedSet {
        let _ = array;
        platform.never()
    }

    /// `Foundation.NSCountedSet.count(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "count(for:)"))]
    pub fn count(&self, object: &NsObject) -> isize {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSCountedSet.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSCountedSet.add(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:)"))]
    pub fn add_(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSCountedSet.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSCountedSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsCountedSet> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSCountedSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCountedSet {
        platform.never()
    }

    /// `Foundation.NSCountedSet.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, object: &NsObject) -> NsCountedSet {
        let _ = object;
        platform.never()
    }
}

/// `Foundation.NSCreateCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSCreateCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsCreateCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsCreateCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCreateCommand {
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

    /// The value, where `object` is a `Foundation.NSCreateCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCreateCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCreateCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCreateCommand {
    /// `Foundation.NSCreateCommand.createClassDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "createClassDescription",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn create_class_description(&self) -> NsScriptClassDescription {
        match self.absent {}
    }

    /// `Foundation.NSCreateCommand.init(commandDescription:)`.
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
    ) -> NsCreateCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSCreateCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsCreateCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSCreateCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsCreateCommand {
        platform.never()
    }
}
