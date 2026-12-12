extension IslandCodecs {
    /// `time::Duration`: its whole seconds, then the nanoseconds of a second beyond them.
    public static var duration: IslandCodec<RustDuration> {
        IslandCodec(
            encode: { (value: RustDuration, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.u64.encode(value.secs, &writer)
                try IslandCodecs.u32.encode(value.nanos, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustDuration in
                let secs = try IslandCodecs.u64.decode(&reader)
                return RustDuration(secs: secs, nanos: try IslandCodecs.u32.decode(&reader))
            })
    }

    /// `net::Ipv4Addr`: the integer of its bits.
    public static var ipv4Addr: IslandCodec<Ipv4Addr> {
        IslandCodec(
            encode: { (value: Ipv4Addr, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.u32.encode(value.bits, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Ipv4Addr in
                Ipv4Addr(bits: try IslandCodecs.u32.decode(&reader))
            })
    }

    /// `net::Ipv6Addr`: the integer of its bits.
    public static var ipv6Addr: IslandCodec<Ipv6Addr> {
        IslandCodec(
            encode: { (value: Ipv6Addr, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.u128.encode(value.bits, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Ipv6Addr in
                Ipv6Addr(bits: try IslandCodecs.u128.decode(&reader))
            })
    }

    /// `net::IpAddr`: the number of its variant, then its address.
    public static var ipAddr: IslandCodec<IpAddr> {
        IslandCodec(
            encode: { (value: IpAddr, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .v4(let address):
                    writer.variant(0)
                    try IslandCodecs.ipv4Addr.encode(address, &writer)
                case .v6(let address):
                    writer.variant(1)
                    try IslandCodecs.ipv6Addr.encode(address, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> IpAddr in
                switch try reader.variant() {
                case 0: return .v4(try IslandCodecs.ipv4Addr.decode(&reader))
                case 1: return .v6(try IslandCodecs.ipv6Addr.decode(&reader))
                case let variant:
                    fatalError("rydshift: the variant \(variant) of the island's answer names no case of an IpAddr")
                }
            })
    }

    /// `net::SocketAddrV4`: its address, then its port.
    public static var socketAddrV4: IslandCodec<SocketAddrV4> {
        IslandCodec(
            encode: { (value: SocketAddrV4, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.ipv4Addr.encode(value.ip(), &writer)
                try IslandCodecs.u16.encode(value.port(), &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> SocketAddrV4 in
                let address = try IslandCodecs.ipv4Addr.decode(&reader)
                return .new(address, try IslandCodecs.u16.decode(&reader))
            })
    }

    /// `net::SocketAddrV6`: its address, its port, its flow and its scope.
    public static var socketAddrV6: IslandCodec<SocketAddrV6> {
        IslandCodec(
            encode: { (value: SocketAddrV6, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.ipv6Addr.encode(value.ip(), &writer)
                try IslandCodecs.u16.encode(value.port(), &writer)
                try IslandCodecs.u32.encode(value.flowinfo(), &writer)
                try IslandCodecs.u32.encode(value.scopeId(), &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> SocketAddrV6 in
                let address = try IslandCodecs.ipv6Addr.decode(&reader)
                let port = try IslandCodecs.u16.decode(&reader)
                let flow = try IslandCodecs.u32.decode(&reader)
                return .new(address, port, flow, try IslandCodecs.u32.decode(&reader))
            })
    }

    /// `net::SocketAddr`: the number of its variant, then its address.
    public static var socketAddr: IslandCodec<SocketAddr> {
        IslandCodec(
            encode: { (value: SocketAddr, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .v4(let address):
                    writer.variant(0)
                    try IslandCodecs.socketAddrV4.encode(address, &writer)
                case .v6(let address):
                    writer.variant(1)
                    try IslandCodecs.socketAddrV6.encode(address, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> SocketAddr in
                switch try reader.variant() {
                case 0: return .v4(try IslandCodecs.socketAddrV4.decode(&reader))
                case 1: return .v6(try IslandCodecs.socketAddrV6.decode(&reader))
                case let variant:
                    fatalError("rydshift: the variant \(variant) of the island's answer names no case of a SocketAddr")
                }
            })
    }
}
