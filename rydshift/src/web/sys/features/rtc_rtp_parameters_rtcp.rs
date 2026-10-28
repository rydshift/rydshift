// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `RTCRtpParameters.rtcp`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_rtcp_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpParametersRtcp {
    _detected: (),
}

impl RtcRtpParametersRtcp {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"rtcp","before":[["codecs","Sequence"],["headerExtensions","Sequence"]]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `WebTransportOptions.allowPooling`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.WebTransport.options_allowPooling_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportOptionsAllowPooling {
    _detected: (),
}

impl WebTransportOptionsAllowPooling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"WebTransport"}},"leading":[{"Text":""}],"route":[{"member":"allowPooling","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `WebTransportOptions.congestionControl`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.WebTransport.options_congestionControl_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportOptionsCongestionControl {
    _detected: (),
}

impl WebTransportOptionsCongestionControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"WebTransport"}},"leading":[{"Text":""}],"route":[{"member":"congestionControl","before":[["allowPooling","Undefined"],["anticipatedConcurrentIncomingBidirectionalStreams","Undefined"],["anticipatedConcurrentIncomingUnidirectionalStreams","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `WebTransportSendOptions.sendOrder`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createBidirectionalStream.options_sendOrder_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSendOptionsSendOrder {
    _detected: (),
}

impl WebTransportSendOptionsSendOrder {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"createBidirectionalStream"}},"leading":[],"route":[{"member":"sendOrder","before":[["sendGroup","Undefined"]]}],"value":null,"trailing":0},{"call":{"Method":{"member":"createUnidirectionalStream"}},"leading":[],"route":[{"member":"sendOrder","before":[["sendGroup","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::WebTransport) -> Option<Self> {
        match target.absent {}
    }
}
