// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSNotification.Name`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSNotification.Name")
)]
pub struct NsNotificationName {
    pub(crate) absent: Absent,
}

impl Clone for NsNotificationName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.NSHTTPCookieManagerCookiesChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSHTTPCookieManagerCookiesChanged")
    )]
    pub fn nshttp_cookie_manager_cookies_changed(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsNotificationName {
        let _ = raw_value;
        platform.never()
    }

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

    /// `Foundation.NSNotification.Name.NSMetadataQueryDidStartGathering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSMetadataQueryDidStartGathering")
    )]
    pub fn ns_metadata_query_did_start_gathering(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSMetadataQueryGatheringProgress`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSMetadataQueryGatheringProgress")
    )]
    pub fn ns_metadata_query_gathering_progress(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSMetadataQueryDidFinishGathering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSMetadataQueryDidFinishGathering")
    )]
    pub fn ns_metadata_query_did_finish_gathering(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSMetadataQueryDidUpdate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSMetadataQueryDidUpdate")
    )]
    pub fn ns_metadata_query_did_update(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSCalendarDayChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSCalendarDayChanged")
    )]
    pub fn ns_calendar_day_changed(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.NSSystemTimeZoneDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSSystemTimeZoneDidChange")
    )]
    pub fn ns_system_time_zone_did_change(platform: Platform) -> NsNotificationName {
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
}
