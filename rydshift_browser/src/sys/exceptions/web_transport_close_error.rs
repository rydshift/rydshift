// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `WebTransportClose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum WebTransportCloseError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<WebTransportCloseError> for crate::Error {
    fn from(error: WebTransportCloseError) -> Self {
        match error {
            WebTransportCloseError::Type(error) => crate::Error::Js(error),
            WebTransportCloseError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `RtcPeerConnectionAddTrack` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcPeerConnectionAddTrackError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<RtcPeerConnectionAddTrackError> for crate::Error {
    fn from(error: RtcPeerConnectionAddTrackError) -> Self {
        match error {
            RtcPeerConnectionAddTrackError::InvalidState(error) => crate::Error::Dom(error),
            RtcPeerConnectionAddTrackError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RtcPeerConnectionRemoveTrack` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcPeerConnectionRemoveTrackError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<RtcPeerConnectionRemoveTrackError> for crate::Error {
    fn from(error: RtcPeerConnectionRemoveTrackError) -> Self {
        match error {
            RtcPeerConnectionRemoveTrackError::InvalidState(error) => crate::Error::Dom(error),
            RtcPeerConnectionRemoveTrackError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RtcPeerConnectionCreateDataChannel` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcPeerConnectionCreateDataChannelError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<RtcPeerConnectionCreateDataChannelError> for crate::Error {
    fn from(error: RtcPeerConnectionCreateDataChannelError) -> Self {
        match error {
            RtcPeerConnectionCreateDataChannelError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            RtcPeerConnectionCreateDataChannelError::Type(error) => crate::Error::Js(error),
            RtcPeerConnectionCreateDataChannelError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RtcRtpTransceiverSetDirection` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcRtpTransceiverSetDirectionError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<RtcRtpTransceiverSetDirectionError> for crate::Error {
    fn from(error: RtcRtpTransceiverSetDirectionError) -> Self {
        match error {
            RtcRtpTransceiverSetDirectionError::InvalidState(error) => crate::Error::Dom(error),
            RtcRtpTransceiverSetDirectionError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `SpeechRecognitionAvailable` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SpeechRecognitionAvailableError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<SpeechRecognitionAvailableError> for crate::Error {
    fn from(error: SpeechRecognitionAvailableError) -> Self {
        match error {
            SpeechRecognitionAvailableError::InvalidState(error) => crate::Error::Dom(error),
            SpeechRecognitionAvailableError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `SpeechRecognitionInstall` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SpeechRecognitionInstallError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<SpeechRecognitionInstallError> for crate::Error {
    fn from(error: SpeechRecognitionInstallError) -> Self {
        match error {
            SpeechRecognitionInstallError::InvalidState(error) => crate::Error::Dom(error),
            SpeechRecognitionInstallError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RemotePlaybackCancelWatchAvailability` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RemotePlaybackCancelWatchAvailabilityError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<RemotePlaybackCancelWatchAvailabilityError> for crate::Error {
    fn from(error: RemotePlaybackCancelWatchAvailabilityError) -> Self {
        match error {
            RemotePlaybackCancelWatchAvailabilityError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotFound(error) => crate::Error::Dom(error),
            RemotePlaybackCancelWatchAvailabilityError::Operation(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::InvalidAccess(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotSupported(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotAllowed(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `RemotePlaybackPrompt` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RemotePlaybackPromptError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<RemotePlaybackPromptError> for crate::Error {
    fn from(error: RemotePlaybackPromptError) -> Self {
        match error {
            RemotePlaybackPromptError::InvalidState(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::Operation(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::InvalidAccess(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::NotSupported(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::NotFound(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::NotAllowed(error) => crate::Error::Dom(error),
        }
    }
}
