// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsConditionLock {
    /// `Foundation.NSConditionLock.init(condition:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(condition:)"))]
    pub fn with_condition(platform: Platform, condition: isize) -> NsConditionLock {
        let _ = condition;
        platform.never()
    }

    /// `Foundation.NSConditionLock.condition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "condition"))]
    pub fn condition(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.lock(whenCondition:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(whenCondition:)"))]
    pub fn lock_when_condition(&self, condition: isize) {
        let _ = condition;
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.try()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "try()"))]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.tryLock(whenCondition:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tryLock(whenCondition:)"))]
    pub fn try_lock(&self, condition: isize) -> bool {
        let _ = condition;
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.unlock(withCondition:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unlock(withCondition:)"))]
    pub fn unlock(&self, condition: isize) {
        let _ = condition;
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.lock(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(before:)"))]
    pub fn lock_before(&self, limit: &Date) -> bool {
        let _ = limit;
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.lock(whenCondition:before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(whenCondition:before:)"))]
    pub fn lock_when_condition_before(&self, condition: isize, limit: &Date) -> bool {
        let _ = (condition, limit);
        match self.absent {}
    }

    /// `Foundation.NSConditionLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSConditionLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsConditionLock {
    /// `Foundation.NSConditionLock.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsConditionLock {
        platform.never()
    }
}

/// `Foundation.NSCountCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSCountCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsCountCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsCountCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCountCommand {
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

    /// The value, where `object` is a `Foundation.NSCountCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCountCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCountCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCountCommand {
    /// `Foundation.NSCountCommand.init(commandDescription:)`.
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
    ) -> NsCountCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSCountCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsCountCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSCountCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsCountCommand {
        platform.never()
    }
}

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
