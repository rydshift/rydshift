// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.mutableOrderedSetValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableOrderedSetValue(forKeyPath:)")
    )]
    pub fn mutable_ordered_set_value_for_key_path(&self, key_path: &str) -> NsMutableOrderedSet {
        let _ = key_path;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableSetValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableSetValue(forKeyPath:)")
    )]
    pub fn mutable_set_value_for_key_path(&self, key_path: &str) -> NsMutableSet {
        let _ = key_path;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setValue(_:forUndefinedKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setValue(_:forUndefinedKey:)")
    )]
    pub fn set_value_for_undefined_key(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setNilValueForKey(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNilValueForKey(_:)"))]
    pub fn set_nil_value_for_key(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isEqual(to:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_equal_to(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isLessThanOrEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isLessThanOrEqual(to:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_less_than_or_equal(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isLessThan(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isLessThan(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_less_than(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isGreaterThanOrEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isGreaterThanOrEqual(to:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_greater_than_or_equal(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isGreaterThan(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isGreaterThan(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_greater_than(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isNotEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isNotEqual(to:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_not_equal(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }
}

impl NsObject {
    /// `ObjectiveC.NSObject.doesContain(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "doesContain(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn does_contain(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isLike(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isLike(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_like(&self, object: &str) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isCaseInsensitiveLike(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isCaseInsensitiveLike(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_case_insensitive_like(&self, object: &str) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingIsEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingIsEqual(to:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_is_equal(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingIsLessThanOrEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingIsLessThanOrEqual(to:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_is_less_than_or_equal(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingIsLessThan(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingIsLessThan(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_is_less_than(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingIsGreaterThanOrEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingIsGreaterThanOrEqual(to:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_is_greater_than_or_equal(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingIsGreaterThan(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingIsGreaterThan(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_is_greater_than(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingBegins(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingBegins(with:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_begins(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.scriptingEnds(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingEnds(with:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_ends(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }
}
