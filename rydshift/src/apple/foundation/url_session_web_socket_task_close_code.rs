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

/// `Foundation.URLThumbnailDictionaryItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLThumbnailDictionaryItem")
)]
pub struct UrlThumbnailDictionaryItem {
    pub(crate) absent: Absent,
}

impl Clone for UrlThumbnailDictionaryItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlThumbnailDictionaryItem {
    /// `Foundation.URLThumbnailDictionaryItem.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UrlThumbnailDictionaryItem {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLThumbnailDictionaryItem.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UrlThumbnailDictionaryItem {
        let _ = raw_value;
        platform.never()
    }
}

/// `Foundation.URLUbiquitousItemDownloadingStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLUbiquitousItemDownloadingStatus")
)]
pub struct UrlUbiquitousItemDownloadingStatus {
    pub(crate) absent: Absent,
}

impl Clone for UrlUbiquitousItemDownloadingStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlUbiquitousItemDownloadingStatus {
    /// `Foundation.URLUbiquitousItemDownloadingStatus.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UrlUbiquitousItemDownloadingStatus {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLUbiquitousItemDownloadingStatus.notDownloaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "notDownloaded"))]
    pub fn not_downloaded(platform: Platform) -> UrlUbiquitousItemDownloadingStatus {
        platform.never()
    }

    /// `Foundation.URLUbiquitousItemDownloadingStatus.downloaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downloaded"))]
    pub fn downloaded(platform: Platform) -> UrlUbiquitousItemDownloadingStatus {
        platform.never()
    }

    /// `Foundation.URLUbiquitousItemDownloadingStatus.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> UrlUbiquitousItemDownloadingStatus {
        platform.never()
    }
}

/// `Foundation.URLUbiquitousSharedItemPermissions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLUbiquitousSharedItemPermissions")
)]
pub struct UrlUbiquitousSharedItemPermissions {
    pub(crate) absent: Absent,
}

impl Clone for UrlUbiquitousSharedItemPermissions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlUbiquitousSharedItemPermissions {
    /// `Foundation.URLUbiquitousSharedItemPermissions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UrlUbiquitousSharedItemPermissions {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLUbiquitousSharedItemPermissions.readOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "readOnly"))]
    pub fn read_only(platform: Platform) -> UrlUbiquitousSharedItemPermissions {
        platform.never()
    }

    /// `Foundation.URLUbiquitousSharedItemPermissions.readWrite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "readWrite"))]
    pub fn read_write(platform: Platform) -> UrlUbiquitousSharedItemPermissions {
        platform.never()
    }
}

/// `Foundation.URLUbiquitousSharedItemRole`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLUbiquitousSharedItemRole")
)]
pub struct UrlUbiquitousSharedItemRole {
    pub(crate) absent: Absent,
}

impl Clone for UrlUbiquitousSharedItemRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlUbiquitousSharedItemRole {
    /// `Foundation.URLUbiquitousSharedItemRole.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UrlUbiquitousSharedItemRole {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLUbiquitousSharedItemRole.owner`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "owner"))]
    pub fn owner(platform: Platform) -> UrlUbiquitousSharedItemRole {
        platform.never()
    }

    /// `Foundation.URLUbiquitousSharedItemRole.participant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "participant"))]
    pub fn participant(platform: Platform) -> UrlUbiquitousSharedItemRole {
        platform.never()
    }
}
