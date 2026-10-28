// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Stream.Event`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.Stream.Event", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StreamEvent(pub usize);

impl StreamEvent {
    /// `Foundation.Stream.Event.openCompleted`.
    pub const OPEN_COMPLETED: StreamEvent = StreamEvent(1);

    /// `Foundation.Stream.Event.hasBytesAvailable`.
    pub const HAS_BYTES_AVAILABLE: StreamEvent = StreamEvent(2);

    /// `Foundation.Stream.Event.hasSpaceAvailable`.
    pub const HAS_SPACE_AVAILABLE: StreamEvent = StreamEvent(4);

    /// `Foundation.Stream.Event.errorOccurred`.
    pub const ERROR_OCCURRED: StreamEvent = StreamEvent(8);

    /// `Foundation.Stream.Event.endEncountered`.
    pub const END_ENCOUNTERED: StreamEvent = StreamEvent(16);
}

impl std::ops::BitOr for StreamEvent {
    type Output = StreamEvent;

    fn bitor(self, other: StreamEvent) -> StreamEvent {
        StreamEvent(self.0 | other.0)
    }
}

/// `Foundation.StreamNetworkServiceTypeValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StreamNetworkServiceTypeValue")
)]
pub struct StreamNetworkServiceTypeValue {
    pub(crate) absent: Absent,
}

impl Clone for StreamNetworkServiceTypeValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StreamNetworkServiceTypeValue {
    /// `Foundation.StreamNetworkServiceTypeValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StreamNetworkServiceTypeValue {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.voIP`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "voIP"))]
    pub fn vo_ip(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.video`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "video"))]
    pub fn video(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "background"))]
    pub fn background(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.voice`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "voice"))]
    pub fn voice(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.callSignaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callSignaling"))]
    pub fn call_signaling(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }
}

/// `Foundation.Stream.PropertyKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Stream.PropertyKey")
)]
pub struct StreamPropertyKey {
    pub(crate) absent: Absent,
}

impl Clone for StreamPropertyKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StreamPropertyKey {
    /// `Foundation.Stream.PropertyKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> StreamPropertyKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.Stream.PropertyKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StreamPropertyKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.Stream.PropertyKey.socketSecurityLevelKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "socketSecurityLevelKey")
    )]
    pub fn socket_security_level_key(platform: Platform) -> StreamPropertyKey {
        platform.never()
    }

    /// `Foundation.Stream.PropertyKey.socksProxyConfigurationKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "socksProxyConfigurationKey")
    )]
    pub fn socks_proxy_configuration_key(platform: Platform) -> StreamPropertyKey {
        platform.never()
    }

    /// `Foundation.Stream.PropertyKey.dataWrittenToMemoryStreamKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dataWrittenToMemoryStreamKey")
    )]
    pub fn data_written_to_memory_stream_key(platform: Platform) -> StreamPropertyKey {
        platform.never()
    }

    /// `Foundation.Stream.PropertyKey.fileCurrentOffsetKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileCurrentOffsetKey")
    )]
    pub fn file_current_offset_key(platform: Platform) -> StreamPropertyKey {
        platform.never()
    }

    /// `Foundation.Stream.PropertyKey.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "networkServiceType"))]
    pub fn network_service_type(platform: Platform) -> StreamPropertyKey {
        platform.never()
    }
}

/// `Foundation.StreamSocketSecurityLevel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StreamSocketSecurityLevel")
)]
pub struct StreamSocketSecurityLevel {
    pub(crate) absent: Absent,
}

impl Clone for StreamSocketSecurityLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StreamSocketSecurityLevel {
    /// `Foundation.StreamSocketSecurityLevel.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StreamSocketSecurityLevel {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StreamSocketSecurityLevel.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> StreamSocketSecurityLevel {
        platform.never()
    }

    /// `Foundation.StreamSocketSecurityLevel.ssLv2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ssLv2"))]
    pub fn ss_lv2(platform: Platform) -> StreamSocketSecurityLevel {
        platform.never()
    }

    /// `Foundation.StreamSocketSecurityLevel.ssLv3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ssLv3"))]
    pub fn ss_lv3(platform: Platform) -> StreamSocketSecurityLevel {
        platform.never()
    }

    /// `Foundation.StreamSocketSecurityLevel.tlSv1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tlSv1"))]
    pub fn tl_sv1(platform: Platform) -> StreamSocketSecurityLevel {
        platform.never()
    }

    /// `Foundation.StreamSocketSecurityLevel.negotiatedSSL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "negotiatedSSL"))]
    pub fn negotiated_ssl(platform: Platform) -> StreamSocketSecurityLevel {
        platform.never()
    }
}
