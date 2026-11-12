/// The witnesses of the addresses' impls: each writes its text padded as `Formatter::pad` pads,
/// for its `Display` and its `Debug` alike; compares as Rust's derives and impls do; hashes the
/// bytes Rust's `Hash` writes; and parses as `FromStr` does.

/// An address whose `Display` writes `text`.
public protocol AddressText {
    var text: [UInt8] { get }
}

extension Ipv4Addr: AddressText {}
extension Ipv6Addr: AddressText {}
extension IpAddr: AddressText {}
extension SocketAddr: AddressText {}
extension SocketAddrV4: AddressText {}
extension SocketAddrV6: AddressText {}

/// `Display` and `Debug` of an address: its text, padded.
public enum AddressShown<Address: AddressText>: DisplayWitness, DebugWitness {
    public typealias Value = Address

    public static func fmt(_ value: Address, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.pad(value.text)
    }
}

/// `u32::from_ne_bytes(octets)` and `u128::from_ne_bytes(octets)`: the bits as the target's own
/// order reads the octets.
func nativeBits(_ address: Ipv4Addr) -> UInt32 {
    #if _endian(little)
        address.bits.byteSwapped
    #else
        address.bits
    #endif
}

func nativeBits(_ address: Ipv6Addr) -> UInt128 {
    #if _endian(little)
        address.bits.byteSwapped
    #else
        address.bits
    #endif
}

extension Ipv4Addr {
    public typealias Display = AddressShown<Ipv4Addr>
    public typealias Debug = AddressShown<Ipv4Addr>
    public typealias Clone = Copied<Ipv4Addr>
    public typealias Copy = Copied<Ipv4Addr>
    public typealias PartialEq = Primitive<Ipv4Addr>
    public typealias PartialOrd = Ordered<Ipv4Addr>
    public typealias Ord = Ordered<Ipv4Addr>

    public enum Hash: HashWitness {
        public typealias Value = Ipv4Addr

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Ipv4Addr, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU32(state, nativeBits(value))
        }
    }

    public enum FromStr: FromStrWitness {
        public typealias Value = Ipv4Addr
        public typealias Err = AddrParseError
        public static func _dropErr(_ err: AddrParseError) throws(Panic) {}
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Ipv4Addr, AddrParseError> {
            Ipv4Addr.fromStr(text)
        }
    }

    /// `PartialEq<IpAddr>` and `PartialOrd<IpAddr>`: equal to a version-four address of its own,
    /// and less than any version-six one.
    public enum PartialEqIp: PartialEqWitness {
        public typealias Value = Ipv4Addr
        public typealias Other = IpAddr
        public static func eq(_ value: Ipv4Addr, _ other: IpAddr, at location: Location) throws(Panic) -> Swift.Bool {
            other == .v4(value)
        }
    }

    public enum PartialOrdIp: PartialOrdWitness {
        public typealias Value = Ipv4Addr
        public typealias Other = IpAddr
        public static func partialCmp(_ value: Ipv4Addr, _ other: IpAddr, at location: Location) throws(Panic)
            -> Ordering?
        {
            Ordering.of(IpAddr.v4(value), other)
        }
    }

    public enum BitAnd: BitAndWitness {
        public typealias Value = Ipv4Addr
        public typealias Rhs = Ipv4Addr
        public typealias Output = Ipv4Addr
        public static func bitand(_ value: Ipv4Addr, _ rhs: Ipv4Addr) throws(Panic) -> Ipv4Addr {
            Ipv4Addr(bits: value.bits & rhs.bits)
        }
    }

    public enum BitOr: BitOrWitness {
        public typealias Value = Ipv4Addr
        public typealias Rhs = Ipv4Addr
        public typealias Output = Ipv4Addr
        public static func bitor(_ value: Ipv4Addr, _ rhs: Ipv4Addr) throws(Panic) -> Ipv4Addr {
            Ipv4Addr(bits: value.bits | rhs.bits)
        }
    }

    public enum Not: NotWitness {
        public typealias Value = Ipv4Addr
        public typealias Output = Ipv4Addr
        public static func not(_ value: Ipv4Addr) throws(Panic) -> Ipv4Addr { Ipv4Addr(bits: ~value.bits) }
    }
}

extension Ipv6Addr {
    public typealias Display = AddressShown<Ipv6Addr>
    public typealias Debug = AddressShown<Ipv6Addr>
    public typealias Clone = Copied<Ipv6Addr>
    public typealias Copy = Copied<Ipv6Addr>
    public typealias PartialEq = Primitive<Ipv6Addr>
    public typealias PartialOrd = Ordered<Ipv6Addr>
    public typealias Ord = Ordered<Ipv6Addr>

    public enum Hash: HashWitness {
        public typealias Value = Ipv6Addr

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Ipv6Addr, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU128(state, nativeBits(value))
        }
    }

    public enum FromStr: FromStrWitness {
        public typealias Value = Ipv6Addr
        public typealias Err = AddrParseError
        public static func _dropErr(_ err: AddrParseError) throws(Panic) {}
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Ipv6Addr, AddrParseError> {
            Ipv6Addr.fromStr(text)
        }
    }

    /// `PartialEq<IpAddr>` and `PartialOrd<IpAddr>`: equal to a version-six address of its own,
    /// and greater than any version-four one.
    public enum PartialEqIp: PartialEqWitness {
        public typealias Value = Ipv6Addr
        public typealias Other = IpAddr
        public static func eq(_ value: Ipv6Addr, _ other: IpAddr, at location: Location) throws(Panic) -> Swift.Bool {
            other == .v6(value)
        }
    }

    public enum PartialOrdIp: PartialOrdWitness {
        public typealias Value = Ipv6Addr
        public typealias Other = IpAddr
        public static func partialCmp(_ value: Ipv6Addr, _ other: IpAddr, at location: Location) throws(Panic)
            -> Ordering?
        {
            Ordering.of(IpAddr.v6(value), other)
        }
    }

    public enum BitAnd: BitAndWitness {
        public typealias Value = Ipv6Addr
        public typealias Rhs = Ipv6Addr
        public typealias Output = Ipv6Addr
        public static func bitand(_ value: Ipv6Addr, _ rhs: Ipv6Addr) throws(Panic) -> Ipv6Addr {
            Ipv6Addr(bits: value.bits & rhs.bits)
        }
    }

    public enum BitOr: BitOrWitness {
        public typealias Value = Ipv6Addr
        public typealias Rhs = Ipv6Addr
        public typealias Output = Ipv6Addr
        public static func bitor(_ value: Ipv6Addr, _ rhs: Ipv6Addr) throws(Panic) -> Ipv6Addr {
            Ipv6Addr(bits: value.bits | rhs.bits)
        }
    }

    public enum Not: NotWitness {
        public typealias Value = Ipv6Addr
        public typealias Output = Ipv6Addr
        public static func not(_ value: Ipv6Addr) throws(Panic) -> Ipv6Addr { Ipv6Addr(bits: ~value.bits) }
    }
}

extension IpAddr {
    public typealias Display = AddressShown<IpAddr>
    public typealias Debug = AddressShown<IpAddr>
    public typealias Clone = Copied<IpAddr>
    public typealias Copy = Copied<IpAddr>
    public typealias PartialEq = Primitive<IpAddr>
    public typealias PartialOrd = Ordered<IpAddr>
    public typealias Ord = Ordered<IpAddr>

    /// The derived `Hash`: the variant's index as an `isize`, then the address.
    public enum Hash: HashWitness {
        public typealias Value = IpAddr

        public static func hash<State, Hashing: HasherWitness>(
            _ value: IpAddr, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            switch value {
            case .v4(let address):
                try Hashing.writeIsize(state, 0)
                try Ipv4Addr.Hash.hash(address, state, hashing)
            case .v6(let address):
                try Hashing.writeIsize(state, 1)
                try Ipv6Addr.Hash.hash(address, state, hashing)
            }
        }
    }

    public enum FromStr: FromStrWitness {
        public typealias Value = IpAddr
        public typealias Err = AddrParseError
        public static func _dropErr(_ err: AddrParseError) throws(Panic) {}
        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<IpAddr, AddrParseError> {
            IpAddr.fromStr(text)
        }
    }

    public enum PartialEqIpv4: PartialEqWitness {
        public typealias Value = IpAddr
        public typealias Other = Ipv4Addr
        public static func eq(_ value: IpAddr, _ other: Ipv4Addr, at location: Location) throws(Panic) -> Swift.Bool {
            value == .v4(other)
        }
    }

    public enum PartialEqIpv6: PartialEqWitness {
        public typealias Value = IpAddr
        public typealias Other = Ipv6Addr
        public static func eq(_ value: IpAddr, _ other: Ipv6Addr, at location: Location) throws(Panic) -> Swift.Bool {
            value == .v6(other)
        }
    }

    public enum PartialOrdIpv4: PartialOrdWitness {
        public typealias Value = IpAddr
        public typealias Other = Ipv4Addr
        public static func partialCmp(_ value: IpAddr, _ other: Ipv4Addr, at location: Location) throws(Panic)
            -> Ordering?
        {
            Ordering.of(value, IpAddr.v4(other))
        }
    }

    public enum PartialOrdIpv6: PartialOrdWitness {
        public typealias Value = IpAddr
        public typealias Other = Ipv6Addr
        public static func partialCmp(_ value: IpAddr, _ other: Ipv6Addr, at location: Location) throws(Panic)
            -> Ordering?
        {
            Ordering.of(value, IpAddr.v6(other))
        }
    }
}

extension Ipv4Addr {
    public enum BitAndAssign: BitAndAssignWitness {
        public typealias Value = Ipv4Addr
        public typealias Rhs = Ipv4Addr
        public static func bitandAssign(_ target: MutRef<Ipv4Addr>, _ rhs: Ipv4Addr) throws(Panic) {
            target.value = Ipv4Addr(bits: target.value.bits & rhs.bits)
        }
    }

    public enum BitOrAssign: BitOrAssignWitness {
        public typealias Value = Ipv4Addr
        public typealias Rhs = Ipv4Addr
        public static func bitorAssign(_ target: MutRef<Ipv4Addr>, _ rhs: Ipv4Addr) throws(Panic) {
            target.value = Ipv4Addr(bits: target.value.bits | rhs.bits)
        }
    }
}

extension Ipv6Addr {
    public enum BitAndAssign: BitAndAssignWitness {
        public typealias Value = Ipv6Addr
        public typealias Rhs = Ipv6Addr
        public static func bitandAssign(_ target: MutRef<Ipv6Addr>, _ rhs: Ipv6Addr) throws(Panic) {
            target.value = Ipv6Addr(bits: target.value.bits & rhs.bits)
        }
    }

    public enum BitOrAssign: BitOrAssignWitness {
        public typealias Value = Ipv6Addr
        public typealias Rhs = Ipv6Addr
        public static func bitorAssign(_ target: MutRef<Ipv6Addr>, _ rhs: Ipv6Addr) throws(Panic) {
            target.value = Ipv6Addr(bits: target.value.bits | rhs.bits)
        }
    }
}
