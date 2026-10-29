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

/// `Foundation.URLFileProtection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLFileProtection")
)]
pub struct UrlFileProtection {
    pub(crate) absent: Absent,
}

impl Clone for UrlFileProtection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlFileProtection {
    /// `Foundation.URLFileProtection.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UrlFileProtection {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLFileProtection.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> UrlFileProtection {
        platform.never()
    }

    /// `Foundation.URLFileProtection.complete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "complete"))]
    pub fn complete(platform: Platform) -> UrlFileProtection {
        platform.never()
    }

    /// `Foundation.URLFileProtection.completeUnlessOpen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "completeUnlessOpen"))]
    pub fn complete_unless_open(platform: Platform) -> UrlFileProtection {
        platform.never()
    }

    /// `Foundation.URLFileProtection.completeUntilFirstUserAuthentication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "completeUntilFirstUserAuthentication")
    )]
    pub fn complete_until_first_user_authentication(platform: Platform) -> UrlFileProtection {
        platform.never()
    }

    /// `Foundation.URLFileProtection.completeWhenUserInactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "completeWhenUserInactive",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn complete_when_user_inactive(platform: Platform) -> UrlFileProtection {
        platform.never()
    }
}

/// `Foundation.URLFileResourceType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLFileResourceType")
)]
pub struct UrlFileResourceType {
    pub(crate) absent: Absent,
}

impl Clone for UrlFileResourceType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlFileResourceType {
    /// `Foundation.URLFileResourceType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UrlFileResourceType {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLFileResourceType.namedPipe`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "namedPipe"))]
    pub fn named_pipe(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.characterSpecial`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "characterSpecial"))]
    pub fn character_special(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.directory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "directory"))]
    pub fn directory(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.blockSpecial`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "blockSpecial"))]
    pub fn block_special(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.regular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regular"))]
    pub fn regular(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.symbolicLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "symbolicLink"))]
    pub fn symbolic_link(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.socket`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "socket"))]
    pub fn socket(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }

    /// `Foundation.URLFileResourceType.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> UrlFileResourceType {
        platform.never()
    }
}

/// `Foundation.URL.FormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.FormatStyle")
)]
pub struct UrlFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for UrlFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
