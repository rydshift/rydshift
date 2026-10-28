// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `WebTransportSendStreamStats`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportSendStreamStats {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesWritten"))]
    pub bytes_written: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesSent"))]
    pub bytes_sent: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesAcknowledged"))]
    pub bytes_acknowledged: Option<u64>,
}

/// The dictionary `WebTransportReceiveStreamStats`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportReceiveStreamStats {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesReceived"))]
    pub bytes_received: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesRead"))]
    pub bytes_read: Option<u64>,
}

/// The dictionary `WebTransportErrorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportErrorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "source"))]
    pub source: Option<WebTransportErrorSource>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "streamErrorCode"))]
    pub stream_error_code: Option<Option<u32>>,
}

/// The enumeration `WebTransportErrorSource`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebTransportErrorSource {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stream"))]
    Stream,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "session"))]
    Session,
}

/// The dictionary `WebTransportDatagramStats`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportDatagramStats {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "droppedIncoming"))]
    pub dropped_incoming: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expiredIncoming"))]
    pub expired_incoming: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expiredOutgoing"))]
    pub expired_outgoing: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "lostOutgoing"))]
    pub lost_outgoing: Option<u64>,
}

/// The dictionary `WebTransportHash`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct WebTransportHash {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "algorithm"))]
    pub algorithm: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: Vec<u8>,
}
