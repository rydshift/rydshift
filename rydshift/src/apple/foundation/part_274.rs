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

/// `Foundation.SortDescriptor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.SortDescriptor")
)]
pub struct SortDescriptor<Compared> {
    pub(crate) absent: Absent,
    compared: PhantomData<Compared>,
}

impl<Compared> Clone for SortDescriptor<Compared> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.compared;
        match self.absent {}
    }
}

impl<Compared> SortDescriptor<Compared> {
    /// `Foundation.SortDescriptor.order`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "order"))]
    pub fn order(&self) -> SortOrder {
        match self.absent {}
    }

    /// Sets `Foundation.SortDescriptor.order`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "order", set))]
    pub fn set_order(&mut self, value: SortOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.SortDescriptor.compare(_:_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:_:)"))]
    pub fn compare(&self, lhs: Compared, rhs: Compared) -> ComparisonResult
    where
        Compared: Copy,
    {
        let _ = (lhs, rhs);
        match self.absent {}
    }

    /// `Foundation.SortDescriptor.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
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
