// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.NSSystemClockDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSSystemClockDidChange")
    )]
    pub fn ns_system_clock_did_change(platform: Platform) -> NsNotificationName {
        platform.never()
    }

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

    /// `Foundation.NSNotification.Name.NSProcessInfoPowerStateDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSProcessInfoPowerStateDidChange")
    )]
    pub fn ns_process_info_power_state_did_change(platform: Platform) -> NsNotificationName {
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

/// `Foundation.NSNull`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSNull"))]
pub struct NsNull {
    pub(crate) absent: Absent,
}

impl Clone for NsNull {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNull {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSNull`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNull> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNull) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsNull {
    /// `Foundation.NSNull.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsNull> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSNull.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsNull {
        platform.never()
    }

    /// `Foundation.NSNull.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSNull.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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
