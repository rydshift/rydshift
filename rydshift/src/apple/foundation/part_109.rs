// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAppleEventDescriptor {
    /// `Foundation.NSAppleEventDescriptor.init(bundleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(bundleIdentifier:)", available = "macOS 15.0")
    )]
    pub fn with_bundle_identifier(
        platform: Platform,
        bundle_identifier: &str,
    ) -> NsAppleEventDescriptor {
        let _ = bundle_identifier;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(applicationURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(applicationURL:)", available = "macOS 15.0")
    )]
    pub fn with_application_url(
        platform: Platform,
        application_url: &Url,
    ) -> NsAppleEventDescriptor {
        let _ = application_url;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.data`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "data", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.booleanValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "booleanValue",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn boolean_value(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.int32Value`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "int32Value", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn int32_value(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.doubleValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "doubleValue", available = "macOS 15.0")
    )]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.stringValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "stringValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn string_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.dateValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dateValue", available = "macOS 15.0")
    )]
    pub fn date_value(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.fileURLValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileURLValue", available = "macOS 15.0")
    )]
    pub fn file_url_value(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.isRecordDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isRecordDescriptor", available = "macOS 15.0")
    )]
    pub fn is_record_descriptor(&self) -> bool {
        match self.absent {}
    }
}

impl NsAppleEventDescriptor {
    /// `Foundation.NSAppleEventDescriptor.numberOfItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "numberOfItems",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.insert(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(_:at:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn insert(&self, descriptor: &NsAppleEventDescriptor, index: isize) {
        let _ = (descriptor, index);
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.atIndex(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "atIndex(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn at_index(&self, index: isize) -> Option<NsAppleEventDescriptor> {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.remove(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "remove(at:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn remove(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSAppleEventDescriptor.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsAppleEventDescriptor> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsAppleEventDescriptor {
        platform.never()
    }
}

/// `Foundation.NSAppleEventManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSAppleEventManager",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsAppleEventManager {
    pub(crate) absent: Absent,
}

impl Clone for NsAppleEventManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAppleEventManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAppleEventManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAppleEventManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAppleEventManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}
