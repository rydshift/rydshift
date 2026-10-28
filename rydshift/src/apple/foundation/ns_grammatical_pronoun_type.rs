// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSGrammaticalPronounType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalPronounType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalPronounType(pub isize);

impl NsGrammaticalPronounType {
    /// `Foundation.NSGrammaticalPronounType.notSet`.
    pub const NOT_SET: NsGrammaticalPronounType = NsGrammaticalPronounType(0);

    /// `Foundation.NSGrammaticalPronounType.personal`.
    pub const PERSONAL: NsGrammaticalPronounType = NsGrammaticalPronounType(1);

    /// `Foundation.NSGrammaticalPronounType.reflexive`.
    pub const REFLEXIVE: NsGrammaticalPronounType = NsGrammaticalPronounType(2);

    /// `Foundation.NSGrammaticalPronounType.possessive`.
    pub const POSSESSIVE: NsGrammaticalPronounType = NsGrammaticalPronounType(3);
}

/// `Foundation.NSHashEnumerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSHashEnumerator")
)]
pub struct NsHashEnumerator {
    absent: Absent,
}

impl Clone for NsHashEnumerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHashEnumerator {
    /// `Foundation.NSHashEnumerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsHashEnumerator {
        platform.never()
    }
}

/// `Foundation.NSHashTableCallBacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSHashTableCallBacks")
)]
pub struct NsHashTableCallBacks {
    absent: Absent,
}

impl Clone for NsHashTableCallBacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHashTableCallBacks {
    /// `Foundation.NSHashTableCallBacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsHashTableCallBacks {
        platform.never()
    }
}

/// `Foundation.NSIndexPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSIndexPath"))]
pub struct NsIndexPath {
    absent: Absent,
}

impl Clone for NsIndexPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsIndexPath {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsIndexPath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsIndexPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsIndexPath {
    /// `Foundation.NSIndexPath.init(index:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(index:)"))]
    pub fn with_index(platform: Platform, index: isize) -> NsIndexPath {
        let _ = index;
        platform.never()
    }

    /// `Foundation.NSIndexPath.adding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adding(_:)"))]
    pub fn adding(&self, index: isize) -> IndexPath {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.removingLastIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removingLastIndex()"))]
    pub fn removing_last_index(&self) -> IndexPath {
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.index(atPosition:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(atPosition:)"))]
    pub fn index_(&self, position: isize) -> isize {
        let _ = position;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other_object: &IndexPath) -> ComparisonResult {
        let _ = other_object;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsIndexPath> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSIndexPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsIndexPath {
        platform.never()
    }
}

/// `Foundation.NSIndexSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSIndexSet"))]
pub struct NsIndexSet {
    absent: Absent,
}

impl Clone for NsIndexSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsIndexSet {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSIndexSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsIndexSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsIndexSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}
