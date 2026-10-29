// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.StreamSOCKSProxyConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StreamSOCKSProxyConfiguration")
)]
pub struct StreamSocksProxyConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for StreamSocksProxyConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StreamSocksProxyConfiguration {
    /// `Foundation.StreamSOCKSProxyConfiguration.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StreamSocksProxyConfiguration {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyConfiguration.hostKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hostKey"))]
    pub fn host_key(platform: Platform) -> StreamSocksProxyConfiguration {
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyConfiguration.portKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portKey"))]
    pub fn port_key(platform: Platform) -> StreamSocksProxyConfiguration {
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyConfiguration.versionKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "versionKey"))]
    pub fn version_key(platform: Platform) -> StreamSocksProxyConfiguration {
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyConfiguration.userKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "userKey"))]
    pub fn user_key(platform: Platform) -> StreamSocksProxyConfiguration {
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyConfiguration.passwordKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "passwordKey"))]
    pub fn password_key(platform: Platform) -> StreamSocksProxyConfiguration {
        platform.never()
    }
}

/// `Foundation.StreamSOCKSProxyVersion`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StreamSOCKSProxyVersion")
)]
pub struct StreamSocksProxyVersion {
    pub(crate) absent: Absent,
}

impl Clone for StreamSocksProxyVersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StreamSocksProxyVersion {
    /// `Foundation.StreamSOCKSProxyVersion.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StreamSocksProxyVersion {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyVersion.version4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "version4"))]
    pub fn version4(platform: Platform) -> StreamSocksProxyVersion {
        platform.never()
    }

    /// `Foundation.StreamSOCKSProxyVersion.version5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "version5"))]
    pub fn version5(platform: Platform) -> StreamSocksProxyVersion {
        platform.never()
    }
}

/// `Foundation.Stream.Status`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.Stream.Status"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StreamStatus(pub usize);
