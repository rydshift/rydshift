// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCompoundPredicateLogicalType {
    /// `Foundation.NSCompoundPredicate.LogicalType.not`.
    pub const NOT: NsCompoundPredicateLogicalType = NsCompoundPredicateLogicalType(0);

    /// `Foundation.NSCompoundPredicate.LogicalType.and`.
    pub const AND: NsCompoundPredicateLogicalType = NsCompoundPredicateLogicalType(1);

    /// `Foundation.NSCompoundPredicate.LogicalType.or`.
    pub const OR: NsCompoundPredicateLogicalType = NsCompoundPredicateLogicalType(2);
}

/// `Foundation.NSCondition`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSCondition"))]
pub struct NsCondition {
    pub(crate) absent: Absent,
}

impl Clone for NsCondition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCondition {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCondition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCondition> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCondition) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCondition {
    /// `Foundation.NSCondition.wait()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "wait()"))]
    pub fn wait(&self) {
        match self.absent {}
    }

    /// `Foundation.NSCondition.wait(until:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "wait(until:)"))]
    pub fn wait_until(&self, limit: &Date) -> bool {
        let _ = limit;
        match self.absent {}
    }

    /// `Foundation.NSCondition.signal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "signal()"))]
    pub fn signal(&self) {
        match self.absent {}
    }

    /// `Foundation.NSCondition.broadcast()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "broadcast()"))]
    pub fn broadcast(&self) {
        match self.absent {}
    }

    /// `Foundation.NSCondition.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSCondition.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCondition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCondition {
        platform.never()
    }

    /// `Foundation.NSCondition.lock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock()"))]
    pub fn lock(&self) {
        match self.absent {}
    }

    /// `Foundation.NSCondition.unlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unlock()"))]
    pub fn unlock(&self) {
        match self.absent {}
    }
}

/// `Foundation.NSConditionLock`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSConditionLock"))]
pub struct NsConditionLock {
    pub(crate) absent: Absent,
}

impl Clone for NsConditionLock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsConditionLock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSConditionLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsConditionLock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsConditionLock) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    pub fn unlock_with_condition(&self, condition: isize) {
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
