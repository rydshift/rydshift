// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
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

    /// `ObjectiveC.NSObject.scriptingContains(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scriptingContains(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scripting_contains(&self, object: &NsObject) -> bool {
        let _ = object;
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

    /// `ObjectiveC.NSObject.setSharedObservers(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSharedObservers(_:)"))]
    pub fn set_shared_observers(
        &self,
        shared_observers: Option<&NsKeyValueSharedObserversSnapshot>,
    ) {
        let _ = shared_observers;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.cancelPreviousPerformRequests(withTarget:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cancelPreviousPerformRequests(withTarget:)")
    )]
    pub fn cancel_previous_perform_requests(platform: Platform, a_target: &NsObject) {
        let _ = a_target;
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
    /// `ObjectiveC.NSObject.accessInstanceVariablesDirectly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessInstanceVariablesDirectly")
    )]
    pub fn access_instance_variables_directly(platform: Platform) -> bool {
        platform.never()
    }

    /// `ObjectiveC.NSObject.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value_for_key(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableArrayValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mutableArrayValue(forKey:)"))]
    pub fn mutable_array_value_for_key(&self, key: &str) -> NsMutableArray {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableOrderedSetValue(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableOrderedSetValue(forKey:)")
    )]
    pub fn mutable_ordered_set_value_for_key(&self, key: &str) -> NsMutableOrderedSet {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableSetValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mutableSetValue(forKey:)"))]
    pub fn mutable_set_value_for_key(&self, key: &str) -> NsMutableSet {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setValue(_:forKeyPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKeyPath:)"))]
    pub fn set_value_for_key_path(&self, value: Option<&NsObject>, key_path: &str) {
        let _ = (value, key_path);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableArrayValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableArrayValue(forKeyPath:)")
    )]
    pub fn mutable_array_value_for_key_path(&self, key_path: &str) -> NsMutableArray {
        let _ = key_path;
        match self.absent {}
    }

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
}
