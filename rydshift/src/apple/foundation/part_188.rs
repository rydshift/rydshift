// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOrderedSet {
    /// `Foundation.NSOrderedSet.isSubset(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSubset(of:)"))]
    pub fn is_subset(&self, other: &NsOrderedSet) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.reverseObjectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reverseObjectEnumerator()"))]
    pub fn reverse_object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.reversed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reversed"))]
    pub fn reversed(&self) -> NsOrderedSet {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description_with_locale(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.description(withLocale:indent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "description(withLocale:indent:)")
    )]
    pub fn description_with_locale_indent(
        &self,
        locale: Option<&NsObject>,
        level: isize,
    ) -> String {
        let _ = (locale, level);
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, object: &NsObject) -> NsOrderedSet {
        let _ = object;
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(orderedSet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(orderedSet:)"))]
    pub fn with_ordered_set(platform: Platform, set: &NsOrderedSet) -> NsOrderedSet {
        let _ = set;
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(orderedSet:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(orderedSet:copyItems:)"))]
    pub fn with_ordered_set_copy_items(
        platform: Platform,
        set: &NsOrderedSet,
        flag: bool,
    ) -> NsOrderedSet {
        let _ = (set, flag);
        platform.never()
    }
}

impl NsOrderedSet {
    /// `Foundation.NSOrderedSet.init(orderedSet:range:copyItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(orderedSet:range:copyItems:)")
    )]
    pub fn with_ordered_set_range_copy_items(
        platform: Platform,
        set: &NsOrderedSet,
        range: NsRange,
        flag: bool,
    ) -> NsOrderedSet {
        let _ = (set, range, flag);
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, array: &[&NsObject]) -> NsOrderedSet {
        let _ = array;
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(array:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:copyItems:)"))]
    pub fn with_array_copy_items(
        platform: Platform,
        set: &[&NsObject],
        flag: bool,
    ) -> NsOrderedSet {
        let _ = (set, flag);
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(array:range:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:range:copyItems:)"))]
    pub fn with_array_range_copy_items(
        platform: Platform,
        set: &[&NsObject],
        range: NsRange,
        flag: bool,
    ) -> NsOrderedSet {
        let _ = (set, range, flag);
        platform.never()
    }

    /// `Foundation.NSOrderedSet.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSOrthography`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSOrthography"))]
pub struct NsOrthography {
    pub(crate) absent: Absent,
}

impl Clone for NsOrthography {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsOrthography {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSOrthography`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOrthography> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOrthography) -> bool {
        let _ = other;
        match self.absent {}
    }
}
