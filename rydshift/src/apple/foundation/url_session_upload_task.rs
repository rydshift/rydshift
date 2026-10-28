// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLSessionUploadTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionUploadTask")
)]
pub struct UrlSessionUploadTask {
    absent: Absent,
}

impl Clone for UrlSessionUploadTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionUploadTask {
    /// The value as a `Foundation.URLSessionDataTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_data_task(&self) -> UrlSessionDataTask {
        match self.absent {}
    }

    /// The value as a `Foundation.URLSessionTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_task(&self) -> UrlSessionTask {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionUploadTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionUploadTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionUploadTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.URLSessionWebSocketTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionWebSocketTask")
)]
pub struct UrlSessionWebSocketTask {
    absent: Absent,
}

impl Clone for UrlSessionWebSocketTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionWebSocketTask {
    /// The value as a `Foundation.URLSessionTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_task(&self) -> UrlSessionTask {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionWebSocketTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionWebSocketTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionWebSocketTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionWebSocketTask {
    /// `Foundation.URLSessionWebSocketTask.cancel(with:reason:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel(with:reason:)"))]
    pub fn cancel(&self, close_code: UrlSessionWebSocketTaskCloseCode, reason: Option<&[u8]>) {
        let _ = (close_code, reason);
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.maximumMessageSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumMessageSize"))]
    pub fn maximum_message_size(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionWebSocketTask.maximumMessageSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumMessageSize", set))]
    pub fn set_maximum_message_size(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.closeCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "closeCode"))]
    pub fn close_code(&self) -> UrlSessionWebSocketTaskCloseCode {
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.closeReason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "closeReason"))]
    pub fn close_reason(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }
}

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
