// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.classFallbacksForKeyedArchiver()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "classFallbacksForKeyedArchiver()")
    )]
    pub fn class_fallbacks_for_keyed_archiver(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `ObjectiveC.NSObject.removeValue(at:fromPropertyWithKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeValue(at:fromPropertyWithKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn remove_value(&self, index: isize, key: &str) {
        let _ = (index, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.willChangeValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willChangeValue(forKey:)"))]
    pub fn will_change_value(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.didChangeValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didChangeValue(forKey:)"))]
    pub fn did_change_value(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.willChange(_:valuesAt:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willChange(_:valuesAt:forKey:)")
    )]
    pub fn will_change(&self, change_kind: NsKeyValueChange, indexes: &IndexSet, key: &str) {
        let _ = (change_kind, indexes, key);
        match self.absent {}
    }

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

    /// `ObjectiveC.NSObject.version()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "version()"))]
    pub fn version(platform: Platform) -> isize {
        platform.never()
    }

    /// `ObjectiveC.NSObject.setVersion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "setVersion(_:)"))]
    pub fn set_version(platform: Platform, a_version: isize) {
        let _ = a_version;
        platform.never()
    }
}

impl NsObject {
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

    /// `ObjectiveC.NSObject.objectSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "objectSpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn object_specifier(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.indicesOfObjects(byEvaluatingObjectSpecifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "indicesOfObjects(byEvaluatingObjectSpecifier:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn indices_of_objects(&self, specifier: &NsScriptObjectSpecifier) -> Option<Vec<NsNumber>> {
        let _ = specifier;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.className`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "className", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn class_name(&self) -> String {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setSharedObservers(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSharedObservers(_:)"))]
    pub fn set_shared_observers(
        &self,
        shared_observers: Option<&NsKeyValueSharedObserversSnapshot>,
    ) {
        let _ = shared_observers;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.accessInstanceVariablesDirectly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessInstanceVariablesDirectly")
    )]
    pub fn access_instance_variables_directly(platform: Platform) -> bool {
        platform.never()
    }
}
