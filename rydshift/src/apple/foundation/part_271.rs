// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlErrorCode {
    /// `Foundation.URLError.Code.cannotMoveFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotMoveFile"))]
    pub fn cannot_move_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.downloadDecodingFailedMidStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "downloadDecodingFailedMidStream")
    )]
    pub fn download_decoding_failed_mid_stream(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.downloadDecodingFailedToComplete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "downloadDecodingFailedToComplete")
    )]
    pub fn download_decoding_failed_to_complete(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.internationalRoamingOff`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "internationalRoamingOff")
    )]
    pub fn international_roaming_off(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.callIsActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callIsActive"))]
    pub fn call_is_active(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.dataNotAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dataNotAllowed"))]
    pub fn data_not_allowed(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.requestBodyStreamExhausted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "requestBodyStreamExhausted")
    )]
    pub fn request_body_stream_exhausted(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.backgroundSessionRequiresSharedContainer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundSessionRequiresSharedContainer")
    )]
    pub fn background_session_requires_shared_container(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.backgroundSessionInUseByAnotherProcess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundSessionInUseByAnotherProcess")
    )]
    pub fn background_session_in_use_by_another_process(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.backgroundSessionWasDisconnected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundSessionWasDisconnected")
    )]
    pub fn background_session_was_disconnected(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

/// `Foundation.URL.FormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.FormatStyle")
)]
pub struct UrlFormatStyle {
    absent: Absent,
}

impl Clone for UrlFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlFormatStyle {
    /// `Foundation.URL.FormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.scheme(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scheme(_:)"))]
    pub fn scheme(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.user(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "user(_:)"))]
    pub fn user(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.password(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "password(_:)"))]
    pub fn password(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.host(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "host(_:)"))]
    pub fn host(&self, strategy: &UrlFormatStyleHostDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.port(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "port(_:)"))]
    pub fn port(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.path(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(_:)"))]
    pub fn path(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.query(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "query(_:)"))]
    pub fn query(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.fragment(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fragment(_:)"))]
    pub fn fragment(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.parseStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parseStrategy"))]
    pub fn parse_strategy(&self) -> UrlParseStrategy {
        match self.absent {}
    }
}

impl UrlFormatStyle {
    /// `Foundation.URL.FormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Url) -> String {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.URL.FormatStyle.Component`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.URL.FormatStyle.Component")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UrlFormatStyleComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scheme"))]
    Scheme,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "user"))]
    User,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "password"))]
    Password,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "host"))]
    Host,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "port"))]
    Port,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "path"))]
    Path,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "query"))]
    Query,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fragment"))]
    Fragment,
}

/// `Foundation.URL.FormatStyle.ComponentDisplayOption`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.FormatStyle.ComponentDisplayOption")
)]
pub struct UrlFormatStyleComponentDisplayOption {
    absent: Absent,
}

impl Clone for UrlFormatStyleComponentDisplayOption {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
