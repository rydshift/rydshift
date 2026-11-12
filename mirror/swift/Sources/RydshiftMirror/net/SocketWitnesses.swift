/// The witnesses of the socket addresses' impls, as their derives make them, and of
/// `AddrParseError`'s.

extension SocketAddrV4 {
    public typealias Display = AddressShown<SocketAddrV4>
    public typealias Debug = AddressShown<SocketAddrV4>
    public typealias Clone = Copied<SocketAddrV4>
    public typealias Copy = Copied<SocketAddrV4>
    public typealias PartialEq = Primitive<SocketAddrV4>
    public typealias PartialOrd = Ordered<SocketAddrV4>
    public typealias Ord = Ordered<SocketAddrV4>

    /// The derived `Hash`: each field in order.
    public enum Hash: HashWitness {
        public typealias Value = SocketAddrV4

        public static func hash<State, Hashing: HasherWitness>(
            _ value: SocketAddrV4, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Ipv4Addr.Hash.hash(value.address, state, hashing)
            try Hashing.writeU16(state, value.portNumber)
        }
    }

    public enum FromStr: FromStrWitness {
        public typealias Value = SocketAddrV4
        public typealias Err = AddrParseError
        public static func _dropErr(_ err: AddrParseError) throws(Panic) {}
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<SocketAddrV4, AddrParseError> {
            SocketAddrV4.fromStr(text)
        }
    }
}

extension SocketAddrV6 {
    public typealias Display = AddressShown<SocketAddrV6>
    public typealias Debug = AddressShown<SocketAddrV6>
    public typealias Clone = Copied<SocketAddrV6>
    public typealias Copy = Copied<SocketAddrV6>
    public typealias PartialEq = Primitive<SocketAddrV6>
    public typealias PartialOrd = Ordered<SocketAddrV6>
    public typealias Ord = Ordered<SocketAddrV6>

    /// The derived `Hash`: each field in order.
    public enum Hash: HashWitness {
        public typealias Value = SocketAddrV6

        public static func hash<State, Hashing: HasherWitness>(
            _ value: SocketAddrV6, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Ipv6Addr.Hash.hash(value.address, state, hashing)
            try Hashing.writeU16(state, value.portNumber)
            try Hashing.writeU32(state, value.flow)
            try Hashing.writeU32(state, value.scope)
        }
    }

    public enum FromStr: FromStrWitness {
        public typealias Value = SocketAddrV6
        public typealias Err = AddrParseError
        public static func _dropErr(_ err: AddrParseError) throws(Panic) {}
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<SocketAddrV6, AddrParseError> {
            SocketAddrV6.fromStr(text)
        }
    }
}

extension SocketAddr {
    public typealias Display = AddressShown<SocketAddr>
    public typealias Debug = AddressShown<SocketAddr>
    public typealias Clone = Copied<SocketAddr>
    public typealias Copy = Copied<SocketAddr>
    public typealias PartialEq = Primitive<SocketAddr>
    public typealias PartialOrd = Ordered<SocketAddr>
    public typealias Ord = Ordered<SocketAddr>

    /// The derived `Hash`: the variant's index as an `isize`, then the socket address.
    public enum Hash: HashWitness {
        public typealias Value = SocketAddr

        public static func hash<State, Hashing: HasherWitness>(
            _ value: SocketAddr, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            switch value {
            case .v4(let address):
                try Hashing.writeIsize(state, 0)
                try SocketAddrV4.Hash.hash(address, state, hashing)
            case .v6(let address):
                try Hashing.writeIsize(state, 1)
                try SocketAddrV6.Hash.hash(address, state, hashing)
            }
        }
    }

    public enum FromStr: FromStrWitness {
        public typealias Value = SocketAddr
        public typealias Err = AddrParseError
        public static func _dropErr(_ err: AddrParseError) throws(Panic) {}
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<SocketAddr, AddrParseError> {
            SocketAddr.fromStr(text)
        }
    }
}

extension AddrParseError {
    /// The message of the kind, padded as `str`'s `Display` pads.
    public enum Display: DisplayWitness {
        public typealias Value = AddrParseError

        public static func fmt(_ value: AddrParseError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str(value.message))
        }
    }

    /// The derived `Debug` of a tuple struct of a fieldless enum: `AddrParseError(Ipv4)`.
    public enum Debug: DebugWitness {
        public typealias Value = AddrParseError

        public static func fmt(_ value: AddrParseError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let kind = value.kindName
            return try Formatter.debugTuple(
                formatter, Str("AddrParseError"),
                [DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(kind)) }])
        }
    }

    public typealias Clone = Copied<AddrParseError>
    public typealias PartialEq = Primitive<AddrParseError>
}
