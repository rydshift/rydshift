// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlError {
    /// `Foundation.URLError.cannotCreateFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotCreateFile"))]
    pub fn cannot_create_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotOpenFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotOpenFile"))]
    pub fn cannot_open_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotCloseFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotCloseFile"))]
    pub fn cannot_close_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotWriteToFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotWriteToFile"))]
    pub fn cannot_write_to_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotRemoveFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotRemoveFile"))]
    pub fn cannot_remove_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotMoveFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotMoveFile"))]
    pub fn cannot_move_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.downloadDecodingFailedMidStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "downloadDecodingFailedMidStream")
    )]
    pub fn download_decoding_failed_mid_stream(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.downloadDecodingFailedToComplete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "downloadDecodingFailedToComplete")
    )]
    pub fn download_decoding_failed_to_complete(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.internationalRoamingOff`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "internationalRoamingOff")
    )]
    pub fn international_roaming_off(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.callIsActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callIsActive"))]
    pub fn call_is_active(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

impl UrlError {
    /// `Foundation.URLError.dataNotAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dataNotAllowed"))]
    pub fn data_not_allowed(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.requestBodyStreamExhausted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "requestBodyStreamExhausted")
    )]
    pub fn request_body_stream_exhausted(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.backgroundSessionRequiresSharedContainer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundSessionRequiresSharedContainer")
    )]
    pub fn background_session_requires_shared_container(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.backgroundSessionInUseByAnotherProcess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundSessionInUseByAnotherProcess")
    )]
    pub fn background_session_in_use_by_another_process(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.backgroundSessionWasDisconnected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundSessionWasDisconnected")
    )]
    pub fn background_session_was_disconnected(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

/// `Foundation.URLError.BackgroundTaskCancelledReason`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.URLError.BackgroundTaskCancelledReason")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UrlErrorBackgroundTaskCancelledReason {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "userForceQuitApplication"))]
    UserForceQuitApplication,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "backgroundUpdatesDisabled"))]
    BackgroundUpdatesDisabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insufficientSystemResources"))]
    InsufficientSystemResources,
}

/// `Foundation.URLError.Code`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLError.Code"))]
pub struct UrlErrorCode {
    pub(crate) absent: Absent,
}

impl Clone for UrlErrorCode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlErrorCode {
    /// `Foundation.URLError.Code.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLError.Code.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UrlErrorCode {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLError.Code.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancelled"))]
    pub fn cancelled(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.badURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "badURL"))]
    pub fn bad_url(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.timedOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "timedOut"))]
    pub fn timed_out(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.unsupportedURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unsupportedURL"))]
    pub fn unsupported_url(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotFindHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotFindHost"))]
    pub fn cannot_find_host(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotConnectToHost`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotConnectToHost")
    )]
    pub fn cannot_connect_to_host(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.networkConnectionLost`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "networkConnectionLost")
    )]
    pub fn network_connection_lost(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}
