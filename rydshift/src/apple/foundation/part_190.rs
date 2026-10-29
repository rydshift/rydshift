// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.didChange(_:valuesAt:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "didChange(_:valuesAt:forKey:)")
    )]
    pub fn did_change(&self, change_kind: NsKeyValueChange, indexes: &IndexSet, key: &str) {
        let _ = (change_kind, indexes, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.automaticallyNotifiesObservers(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "automaticallyNotifiesObservers(forKey:)")
    )]
    pub fn automatically_notifies_observers(platform: Platform, key: &str) -> bool {
        let _ = key;
        platform.never()
    }

    /// `ObjectiveC.NSObject.classDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "classDescription",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn class_description(&self) -> NsClassDescription {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.attributeKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributeKeys",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn attribute_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.toOneRelationshipKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "toOneRelationshipKeys",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn to_one_relationship_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.toManyRelationshipKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "toManyRelationshipKeys",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn to_many_relationship_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.inverse(forRelationshipKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "inverse(forRelationshipKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn inverse(&self, relationship_key: &str) -> Option<String> {
        let _ = relationship_key;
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
}

impl NsObject {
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
}
