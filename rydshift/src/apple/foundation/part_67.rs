// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableDictionary {
    /// `Foundation.NSMutableDictionary.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, a_key: &NsObject) {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.setObject(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setObject(_:forKey:)"))]
    pub fn set_object(&self, an_object: &NsObject, a_key: &AnyNsCopying) {
        let _ = (an_object, a_key);
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableDictionary {
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, num_items: isize) -> NsMutableDictionary {
        let _ = num_items;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableDictionary> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.removeAllObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllObjects()"))]
    pub fn remove_all_objects(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.removeObjects(forKeys:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(forKeys:)"))]
    pub fn remove_objects(&self, key_array: &[&NsObject]) {
        let _ = key_array;
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init(sharedKeySet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(sharedKeySet:)"))]
    pub fn with_shared_key_set(platform: Platform, keyset: &NsObject) -> NsMutableDictionary {
        let _ = keyset;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(dictionary:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(dictionary:)"))]
    pub fn with_dictionary(
        platform: Platform,
        other_dictionary: &NsDictionary,
    ) -> NsMutableDictionary {
        let _ = other_dictionary;
        platform.never()
    }
}

impl NsMutableDictionary {
    /// `Foundation.NSMutableDictionary.init(object:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:forKey:)"))]
    pub fn with_object_for_key(
        platform: Platform,
        object: &NsObject,
        key: &AnyNsCopying,
    ) -> NsMutableDictionary {
        let _ = (object, key);
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(objects:forKeys:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(objects:forKeys:)"))]
    pub fn with_objects_for_keys(
        platform: Platform,
        objects: &[&NsObject],
        keys: &[&AnyNsCopying],
    ) -> NsMutableDictionary {
        let _ = (objects, keys);
        platform.never()
    }
}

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
    /// `Foundation.NSNotification.Name.NSFileHandleReadToEndOfFileCompletion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSFileHandleReadToEndOfFileCompletion")
    )]
    pub fn ns_file_handle_read_to_end_of_file_completion(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSFileHandleConnectionAccepted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSFileHandleConnectionAccepted")
    )]
    pub fn ns_file_handle_connection_accepted(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSFileHandleDataAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSFileHandleDataAvailable")
    )]
    pub fn ns_file_handle_data_available(platform: Platform) -> NsNotificationName {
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

    /// `Foundation.NSNotification.Name.NSProcessInfoPowerStateDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSProcessInfoPowerStateDidChange")
    )]
    pub fn ns_process_info_power_state_did_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsNotificationName {
        let _ = raw_value;
        platform.never()
    }
}
