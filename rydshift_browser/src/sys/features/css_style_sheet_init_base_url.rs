// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `CSSStyleSheetInit.baseURL`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.CSSStyleSheet.options_baseURL_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleSheetInitBaseUrl {
    _detected: (),
}

impl CssStyleSheetInitBaseUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"CSSStyleSheet"}},"leading":[],"route":[{"member":"baseURL","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `WebTransportOptions.allowPooling`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.WebTransport.options_allowPooling_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportOptionsAllowPooling {
    _detected: (),
}

impl WebTransportOptionsAllowPooling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"WebTransport"}},"leading":[{"Text":""}],"route":[{"member":"allowPooling","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `WebTransportOptions.congestionControl`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.WebTransport.options_congestionControl_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportOptionsCongestionControl {
    _detected: (),
}

impl WebTransportOptionsCongestionControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"WebTransport"}},"leading":[{"Text":""}],"route":[{"member":"congestionControl","before":[["allowPooling","Undefined"],["anticipatedConcurrentIncomingBidirectionalStreams","Undefined"],["anticipatedConcurrentIncomingUnidirectionalStreams","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `WebTransportSendOptions.sendOrder`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createBidirectionalStream.options_sendOrder_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSendOptionsSendOrder {
    _detected: (),
}

impl WebTransportSendOptionsSendOrder {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"createBidirectionalStream"}},"leading":[],"route":[{"member":"sendOrder","before":[["sendGroup","Undefined"]]}],"value":null,"trailing":0},{"call":{"Method":{"member":"createUnidirectionalStream"}},"leading":[],"route":[{"member":"sendOrder","before":[["sendGroup","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::WebTransport) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCConfiguration.iceCandidatePoolSize`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnection.RTCPeerConnection.configuration_iceCandidatePoolSize_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcConfigurationIceCandidatePoolSize {
    _detected: (),
}

impl RtcConfigurationIceCandidatePoolSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"RTCPeerConnection"}},"leading":[],"route":[{"member":"iceCandidatePoolSize","before":[["bundlePolicy","Undefined"],["certificates","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `RTCRtpParameters.codecs`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_codecs_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpParametersCodecs {
    _detected: (),
}

impl RtcRtpParametersCodecs {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"codecs","before":[]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCRtpSendParameters.degradationPreference`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_degradationPreference_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpSendParametersDegradationPreference {
    _detected: (),
}

impl RtcRtpSendParametersDegradationPreference {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"degradationPreference","before":[["codecs","Sequence"],["headerExtensions","Sequence"],["rtcp",{"Object":[]}]]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}
