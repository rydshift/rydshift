// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLSessionWebSocketTask.CloseCode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSessionWebSocketTask.CloseCode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionWebSocketTaskCloseCode(pub isize);

impl UrlSessionWebSocketTaskCloseCode {
    /// `Foundation.URLSessionWebSocketTask.CloseCode.invalid`.
    pub const INVALID: UrlSessionWebSocketTaskCloseCode = UrlSessionWebSocketTaskCloseCode(0);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.normalClosure`.
    pub const NORMAL_CLOSURE: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1000);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.goingAway`.
    pub const GOING_AWAY: UrlSessionWebSocketTaskCloseCode = UrlSessionWebSocketTaskCloseCode(1001);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.protocolError`.
    pub const PROTOCOL_ERROR: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1002);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.unsupportedData`.
    pub const UNSUPPORTED_DATA: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1003);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.noStatusReceived`.
    pub const NO_STATUS_RECEIVED: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1005);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.abnormalClosure`.
    pub const ABNORMAL_CLOSURE: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1006);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.invalidFramePayloadData`.
    pub const INVALID_FRAME_PAYLOAD_DATA: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1007);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.policyViolation`.
    pub const POLICY_VIOLATION: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1008);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.messageTooBig`.
    pub const MESSAGE_TOO_BIG: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1009);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.mandatoryExtensionMissing`.
    pub const MANDATORY_EXTENSION_MISSING: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1010);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.internalServerError`.
    pub const INTERNAL_SERVER_ERROR: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1011);

    /// `Foundation.URLSessionWebSocketTask.CloseCode.tlsHandshakeFailure`.
    pub const TLS_HANDSHAKE_FAILURE: UrlSessionWebSocketTaskCloseCode =
        UrlSessionWebSocketTaskCloseCode(1015);
}

/// `Foundation.UserDefaults`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UserDefaults"))]
pub struct UserDefaults {
    absent: Absent,
}

impl Clone for UserDefaults {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UserDefaults {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UserDefaults`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UserDefaults> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UserDefaults) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UserDefaults {
    /// `Foundation.UserDefaults.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> UserDefaults {
        platform.never()
    }

    /// `Foundation.UserDefaults.resetStandardUserDefaults()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "resetStandardUserDefaults()")
    )]
    pub fn reset_standard_user_defaults(platform: Platform) {
        platform.never()
    }

    /// `Foundation.UserDefaults.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UserDefaults {
        platform.never()
    }

    /// `Foundation.UserDefaults.init(suiteName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(suiteName:)"))]
    pub fn with_suite_name(platform: Platform, suitename: Option<&str>) -> Option<UserDefaults> {
        let _ = suitename;
        platform.never()
    }

    /// `Foundation.UserDefaults.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, default_name: &str) {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.string(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forKey:)"))]
    pub fn string(&self, default_name: &str) -> Option<String> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.data(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forKey:)"))]
    pub fn data(&self, default_name: &str) -> Option<Vec<u8>> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.stringArray(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stringArray(forKey:)"))]
    pub fn string_array(&self, default_name: &str) -> Option<Vec<String>> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.integer(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "integer(forKey:)"))]
    pub fn integer(&self, default_name: &str) -> isize {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.float(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "float(forKey:)"))]
    pub fn float(&self, default_name: &str) -> f32 {
        let _ = default_name;
        match self.absent {}
    }
}
