// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableSet {
    /// `Foundation.NSMutableSet.init(collectionViewIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(collectionViewIndexPath:)")
    )]
    pub fn with_collection_view_index_path(
        platform: Platform,
        index_path: &IndexPath,
    ) -> NsMutableSet {
        let _ = index_path;
        platform.never()
    }

    /// `Foundation.NSMutableSet.init(collectionViewIndexPaths:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(collectionViewIndexPaths:)")
    )]
    pub fn with_collection_view_index_paths(
        platform: Platform,
        index_paths: &[&IndexPath],
    ) -> NsMutableSet {
        let _ = index_paths;
        platform.never()
    }
}

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.NSSpellCheckerDidChangeAutomaticInlinePrediction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSSpellCheckerDidChangeAutomaticInlinePrediction",
            module = "AppKit"
        )
    )]
    pub fn ns_spell_checker_did_change_automatic_inline_prediction(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationProtectedDataWillBecomeUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationProtectedDataWillBecomeUnavailable",
            module = "AppKit"
        )
    )]
    pub fn ns_application_protected_data_will_become_unavailable(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationProtectedDataDidBecomeAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationProtectedDataDidBecomeAvailable",
            module = "AppKit"
        )
    )]
    pub fn ns_application_protected_data_did_become_available(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationShouldBeginSuppressingHighDynamicRangeContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationShouldBeginSuppressingHighDynamicRangeContent",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn ns_application_should_begin_suppressing_high_dynamic_range_content(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsNotificationName {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationShouldEndSuppressingHighDynamicRangeContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationShouldEndSuppressingHighDynamicRangeContent",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn ns_application_should_end_suppressing_high_dynamic_range_content(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsNotificationName {
        let _ = since;
        platform.never()
    }
}

impl NsObject {
    /// `ObjectiveC.NSObject.exposeBinding(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "exposeBinding(_:)", module = "AppKit")
    )]
    pub fn expose_binding(platform: Platform, binding: &NsBindingName) {
        let _ = binding;
        platform.never()
    }

    /// `ObjectiveC.NSObject.exposedBindings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "exposedBindings", module = "AppKit")
    )]
    pub fn exposed_bindings(&self) -> Vec<NsBindingName> {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.unbind(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unbind(_:)", module = "AppKit")
    )]
    pub fn unbind(&self, binding: &NsBindingName) {
        let _ = binding;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.accessibilityIndex(ofChild:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityIndex(ofChild:)", module = "AppKit")
    )]
    pub fn accessibility_index(&self, child: &NsObject) -> isize {
        let _ = child;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.accessibilityArrayAttributeCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityArrayAttributeCount(_:)", module = "AppKit")
    )]
    pub fn accessibility_array_attribute_count(
        &self,
        attribute: &NsAccessibilityAttribute,
    ) -> isize {
        let _ = attribute;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.accessibilityNotifiesWhenDestroyed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityNotifiesWhenDestroyed", module = "AppKit")
    )]
    pub fn accessibility_notifies_when_destroyed(&self) -> bool {
        match self.absent {}
    }
}

impl NsSet {
    /// `Foundation.NSSet.init(collectionViewIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(collectionViewIndexPath:)", module = "AppKit")
    )]
    pub fn with_collection_view_index_path(platform: Platform, index_path: &IndexPath) -> NsSet {
        let _ = index_path;
        platform.never()
    }

    /// `Foundation.NSSet.init(collectionViewIndexPaths:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(collectionViewIndexPaths:)", module = "AppKit")
    )]
    pub fn with_collection_view_index_paths(
        platform: Platform,
        index_paths: &[&IndexPath],
    ) -> NsSet {
        let _ = index_paths;
        platform.never()
    }
}

impl Nsurl {
    /// `Foundation.NSURL.init(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(from:)", module = "AppKit")
    )]
    pub fn with_from(platform: Platform, paste_board: &NsPasteboard) -> Option<Nsurl> {
        let _ = paste_board;
        platform.never()
    }

    /// `Foundation.NSURL.write(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(to:)", module = "AppKit")
    )]
    pub fn write(&self, paste_board: &NsPasteboard) {
        let _ = paste_board;
        match self.absent {}
    }
}

impl RunLoopMode {
    /// `Foundation.RunLoop.Mode.modalPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "modalPanel", module = "AppKit")
    )]
    pub fn modal_panel(platform: Platform) -> RunLoopMode {
        platform.never()
    }

    /// `Foundation.RunLoop.Mode.eventTracking`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "eventTracking", module = "AppKit")
    )]
    pub fn event_tracking(platform: Platform) -> RunLoopMode {
        platform.never()
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.labelColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "labelColor", module = "AppKit")
    )]
    pub fn label_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.customIcon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customIcon", module = "AppKit")
    )]
    pub fn custom_icon(&self) -> Option<NsImage> {
        match self.absent {}
    }
}
