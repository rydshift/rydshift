// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCompoundPredicate {
    /// `Foundation.NSCompoundPredicate.init(type:subpredicates:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:subpredicates:)"))]
    pub fn with_type_subpredicates(
        platform: Platform,
        type_: NsCompoundPredicateLogicalType,
        subpredicates: &[&NsPredicate],
    ) -> NsCompoundPredicate {
        let _ = (type_, subpredicates);
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsCompoundPredicate> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.compoundPredicateType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compoundPredicateType"))]
    pub fn compound_predicate_type(&self) -> NsCompoundPredicateLogicalType {
        match self.absent {}
    }

    /// `Foundation.NSCompoundPredicate.init(andPredicateWithSubpredicates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(andPredicateWithSubpredicates:)")
    )]
    pub fn with_and_predicate_with_subpredicates(
        platform: Platform,
        subpredicates: &[&NsPredicate],
    ) -> NsCompoundPredicate {
        let _ = subpredicates;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(orPredicateWithSubpredicates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(orPredicateWithSubpredicates:)")
    )]
    pub fn with_or_predicate_with_subpredicates(
        platform: Platform,
        subpredicates: &[&NsPredicate],
    ) -> NsCompoundPredicate {
        let _ = subpredicates;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init(notPredicateWithSubpredicate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(notPredicateWithSubpredicate:)")
    )]
    pub fn with_not_predicate_with_subpredicate(
        platform: Platform,
        predicate: &NsPredicate,
    ) -> NsCompoundPredicate {
        let _ = predicate;
        platform.never()
    }

    /// `Foundation.NSCompoundPredicate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCompoundPredicate {
        platform.never()
    }
}

/// `Foundation.NSCompoundPredicate.LogicalType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCompoundPredicate.LogicalType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCompoundPredicateLogicalType(pub usize);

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
