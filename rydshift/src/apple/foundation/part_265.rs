// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SocketPort {
    /// `Foundation.SocketPort.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> SocketPort {
        platform.never()
    }

    /// `Foundation.SocketPort.init(tcpPort:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(tcpPort:)", available = "macOS 15.0")
    )]
    pub fn with_tcp_port(platform: Platform, port: u16) -> Option<SocketPort> {
        let _ = port;
        platform.never()
    }

    /// `Foundation.SocketPort.init(protocolFamily:socketType:protocol:address:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(protocolFamily:socketType:protocol:address:)",
            available = "macOS 15.0"
        )
    )]
    pub fn with_protocol_family_socket_type_protocol_address(
        platform: Platform,
        family: i32,
        type_: i32,
        protocol: i32,
        address: &[u8],
    ) -> Option<SocketPort> {
        let _ = (family, type_, protocol, address);
        platform.never()
    }

    /// `Foundation.SocketPort.init(protocolFamily:socketType:protocol:socket:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(protocolFamily:socketType:protocol:socket:)",
            available = "macOS 15.0"
        )
    )]
    pub fn with_protocol_family_socket_type_protocol_socket(
        platform: Platform,
        family: i32,
        type_: i32,
        protocol: i32,
        sock: i32,
    ) -> Option<SocketPort> {
        let _ = (family, type_, protocol, sock);
        platform.never()
    }

    /// `Foundation.SocketPort.init(remoteWithTCPPort:host:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(remoteWithTCPPort:host:)", available = "macOS 15.0")
    )]
    pub fn with_remote_with_tcp_port_host(
        platform: Platform,
        port: u16,
        host_name: Option<&str>,
    ) -> Option<SocketPort> {
        let _ = (port, host_name);
        platform.never()
    }

    /// `Foundation.SocketPort.init(remoteWithProtocolFamily:socketType:protocol:address:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(remoteWithProtocolFamily:socketType:protocol:address:)",
            available = "macOS 15.0"
        )
    )]
    pub fn with_remote_with_protocol_family_socket_type_protocol_address(
        platform: Platform,
        family: i32,
        type_: i32,
        protocol: i32,
        address: &[u8],
    ) -> SocketPort {
        let _ = (family, type_, protocol, address);
        platform.never()
    }

    /// `Foundation.SocketPort.protocolFamily`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "protocolFamily", available = "macOS 15.0")
    )]
    pub fn protocol_family(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.SocketPort.socketType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "socketType", available = "macOS 15.0")
    )]
    pub fn socket_type(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.SocketPort.protocol`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "protocol", available = "macOS 15.0")
    )]
    pub fn protocol(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.SocketPort.address`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "address", available = "macOS 15.0")
    )]
    pub fn address(&self) -> Vec<u8> {
        match self.absent {}
    }
}

impl SocketPort {
    /// `Foundation.SocketPort.socket`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "socket", available = "macOS 15.0")
    )]
    pub fn socket(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.SocketPort.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0")
    )]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<SocketPort> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.SortOrder`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.SortOrder"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SortOrder {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forward"))]
    Forward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reverse"))]
    Reverse,
}

/// `Foundation.Stream`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Stream"))]
pub struct Stream {
    pub(crate) absent: Absent,
}

impl Clone for Stream {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Stream {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Stream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Stream> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Stream) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Stream {
    /// `Foundation.Stream.open()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "open()"))]
    pub fn open(&self) {
        match self.absent {}
    }

    /// `Foundation.Stream.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `Foundation.Stream.setProperty(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setProperty(_:forKey:)"))]
    pub fn set_property(&self, property: Option<&NsObject>, key: &StreamPropertyKey) -> bool {
        let _ = (property, key);
        match self.absent {}
    }

    /// `Foundation.Stream.schedule(in:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "schedule(in:forMode:)"))]
    pub fn schedule(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Stream.remove(from:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(from:forMode:)"))]
    pub fn remove(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Stream.streamStatus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "streamStatus"))]
    pub fn stream_status(&self) -> StreamStatus {
        match self.absent {}
    }

    /// `Foundation.Stream.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Stream {
        platform.never()
    }
}
