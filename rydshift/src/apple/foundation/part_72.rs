// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsObject {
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

    /// `ObjectiveC.NSObject.setValue(_:forKeyPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKeyPath:)"))]
    pub fn set_value_for_key_path(&self, value: Option<&NsObject>, key_path: &str) {
        let _ = (value, key_path);
        match self.absent {}
    }
}
