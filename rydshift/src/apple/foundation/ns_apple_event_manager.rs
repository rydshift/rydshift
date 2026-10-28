// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsAppleEventManager {
    /// `Foundation.NSAppleEventManager.shared()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "shared()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn shared(platform: Platform) -> NsAppleEventManager {
        platform.never()
    }

    /// `Foundation.NSAppleEventManager.currentAppleEvent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "currentAppleEvent",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn current_apple_event(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventManager.currentReplyAppleEvent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "currentReplyAppleEvent",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn current_reply_apple_event(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// `Foundation.NSAppleEventManager.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsAppleEventManager {
        platform.never()
    }
}

/// `Foundation.NSAppleScript`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSAppleScript",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsAppleScript {
    pub(crate) absent: Absent,
}

impl Clone for NsAppleScript {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAppleScript {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAppleScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAppleScript> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAppleScript) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAppleScript {
    /// `Foundation.NSAppleScript.init(source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(source:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_source(platform: Platform, source: &str) -> Option<NsAppleScript> {
        let _ = source;
        platform.never()
    }

    /// `Foundation.NSAppleScript.source`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "source", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn source(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSAppleScript.isCompiled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isCompiled", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_compiled(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSAppleScript.errorMessage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "errorMessage", available = "macOS 15.0")
    )]
    pub fn error_message(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.NSAppleScript.errorNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "errorNumber", available = "macOS 15.0")
    )]
    pub fn error_number(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.NSAppleScript.errorAppName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "errorAppName", available = "macOS 15.0")
    )]
    pub fn error_app_name(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.NSAppleScript.errorBriefMessage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "errorBriefMessage", available = "macOS 15.0")
    )]
    pub fn error_brief_message(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.NSAppleScript.errorRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "errorRange", available = "macOS 15.0")
    )]
    pub fn error_range(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.NSAppleScript.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsAppleScript {
        platform.never()
    }
}
