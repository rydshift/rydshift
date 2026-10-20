// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `WebTransportSendStreamStats`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportSendStreamStats {
    #[cfg_attr(rydshift, rydshift::host(member = "bytesWritten"))]
    pub bytes_written: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "bytesSent"))]
    pub bytes_sent: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "bytesAcknowledged"))]
    pub bytes_acknowledged: Option<u64>,
}

/// The dictionary `WebTransportReceiveStreamStats`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportReceiveStreamStats {
    #[cfg_attr(rydshift, rydshift::host(member = "bytesReceived"))]
    pub bytes_received: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "bytesRead"))]
    pub bytes_read: Option<u64>,
}

/// The dictionary `WebTransportErrorOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportErrorOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<WebTransportErrorSource>,
    #[cfg_attr(rydshift, rydshift::host(member = "streamErrorCode"))]
    pub stream_error_code: Option<Option<u32>>,
}

/// The enumeration `WebTransportErrorSource`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebTransportErrorSource {
    #[cfg_attr(rydshift, rydshift::host(value = "stream"))]
    Stream,
    #[cfg_attr(rydshift, rydshift::host(value = "session"))]
    Session,
}

/// The dictionary `WebTransportDatagramStats`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportDatagramStats {
    #[cfg_attr(rydshift, rydshift::host(member = "droppedIncoming"))]
    pub dropped_incoming: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "expiredIncoming"))]
    pub expired_incoming: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "expiredOutgoing"))]
    pub expired_outgoing: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "lostOutgoing"))]
    pub lost_outgoing: Option<u64>,
}

/// The dictionary `WebTransportHash`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct WebTransportHash {
    #[cfg_attr(rydshift, rydshift::host(member = "algorithm"))]
    pub algorithm: String,
    #[cfg_attr(rydshift, rydshift::host(member = "value"))]
    pub value: Vec<u8>,
}
