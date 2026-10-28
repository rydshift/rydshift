// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl StreamStatus {
    /// `Foundation.Stream.Status.notOpen`.
    pub const NOT_OPEN: StreamStatus = StreamStatus(0);

    /// `Foundation.Stream.Status.opening`.
    pub const OPENING: StreamStatus = StreamStatus(1);

    /// `Foundation.Stream.Status.open`.
    pub const OPEN: StreamStatus = StreamStatus(2);

    /// `Foundation.Stream.Status.reading`.
    pub const READING: StreamStatus = StreamStatus(3);

    /// `Foundation.Stream.Status.writing`.
    pub const WRITING: StreamStatus = StreamStatus(4);

    /// `Foundation.Stream.Status.atEnd`.
    pub const AT_END: StreamStatus = StreamStatus(5);

    /// `Foundation.Stream.Status.closed`.
    pub const CLOSED: StreamStatus = StreamStatus(6);

    /// `Foundation.Stream.Status.error`.
    pub const ERROR: StreamStatus = StreamStatus(7);
}

/// `Foundation.StringEncodingDetectionOptionsKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StringEncodingDetectionOptionsKey")
)]
pub struct StringEncodingDetectionOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for StringEncodingDetectionOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StringEncodingDetectionOptionsKey {
    /// `Foundation.StringEncodingDetectionOptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> StringEncodingDetectionOptionsKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.suggestedEncodingsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "suggestedEncodingsKey")
    )]
    pub fn suggested_encodings_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.disallowedEncodingsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disallowedEncodingsKey")
    )]
    pub fn disallowed_encodings_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.useOnlySuggestedEncodingsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "useOnlySuggestedEncodingsKey")
    )]
    pub fn use_only_suggested_encodings_key(
        platform: Platform,
    ) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.allowLossyKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowLossyKey"))]
    pub fn allow_lossy_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.fromWindowsKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fromWindowsKey"))]
    pub fn from_windows_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.lossySubstitutionKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lossySubstitutionKey")
    )]
    pub fn lossy_substitution_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.likelyLanguageKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "likelyLanguageKey"))]
    pub fn likely_language_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }
}

/// `Foundation.StringStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.StringStyle"))]
pub struct StringStyle {
    pub(crate) absent: Absent,
}

impl Clone for StringStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
