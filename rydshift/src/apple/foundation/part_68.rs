// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsNotificationName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSClassDescriptionNeededForClass`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSClassDescriptionNeededForClass",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_class_description_needed_for_class(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUbiquityIdentityDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUbiquityIdentityDidChange")
    )]
    pub fn ns_ubiquity_identity_did_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSHTTPCookieManagerCookiesChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSHTTPCookieManagerCookiesChanged")
    )]
    pub fn nshttp_cookie_manager_cookies_changed(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSAppleEventManagerWillProcessFirstEvent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSAppleEventManagerWillProcessFirstEvent",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_apple_event_manager_will_process_first_event(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSSystemTimeZoneDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSSystemTimeZoneDidChange")
    )]
    pub fn ns_system_time_zone_did_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerCheckpoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerCheckpoint")
    )]
    pub fn ns_undo_manager_checkpoint(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerWillUndoChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerWillUndoChange")
    )]
    pub fn ns_undo_manager_will_undo_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerWillRedoChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerWillRedoChange")
    )]
    pub fn ns_undo_manager_will_redo_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerDidUndoChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerDidUndoChange")
    )]
    pub fn ns_undo_manager_did_undo_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.NSUndoManagerDidRedoChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerDidRedoChange")
    )]
    pub fn ns_undo_manager_did_redo_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerDidOpenUndoGroup`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerDidOpenUndoGroup")
    )]
    pub fn ns_undo_manager_did_open_undo_group(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerWillCloseUndoGroup`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerWillCloseUndoGroup")
    )]
    pub fn ns_undo_manager_will_close_undo_group(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSUndoManagerDidCloseUndoGroup`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSUndoManagerDidCloseUndoGroup")
    )]
    pub fn ns_undo_manager_did_close_undo_group(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSSystemClockDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSSystemClockDidChange")
    )]
    pub fn ns_system_clock_did_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSBundleResourceRequestLowDiskSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSBundleResourceRequestLowDiskSpace",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_bundle_resource_request_low_disk_space(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSExtensionHostWillEnterForeground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSExtensionHostWillEnterForeground",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_extension_host_will_enter_foreground(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSExtensionHostDidEnterBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSExtensionHostDidEnterBackground",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_extension_host_did_enter_background(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSExtensionHostWillResignActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSExtensionHostWillResignActive",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_extension_host_will_resign_active(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSExtensionHostDidBecomeActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSExtensionHostDidBecomeActive",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn ns_extension_host_did_become_active(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

/// `Foundation.NSNumber`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSNumber"))]
pub struct NsNumber {
    pub(crate) absent: Absent,
}

impl Clone for NsNumber {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNumber {
    /// The value as a `Foundation.NSValue`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_value(&self) -> NsValue {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNumber> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNumber) -> bool {
        let _ = other;
        match self.absent {}
    }
}
