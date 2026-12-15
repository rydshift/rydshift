#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// What holds an open descriptor, as each of `File`, `OwnedFd`, `BorrowedFd`, a pipe's end and a
/// child's stream does: each is made of another's descriptor as it is.
public protocol DescriptorHolder {
    var fd: Int32 { get }
    init(fd: Int32)
}

/// A standard stream of the process, and a lock of one, which lends its number and owns none.
public protocol StandardDescriptor {
    static var standardFd: Int32 { get }
}

/// What reaches the value it points to: a box, an `Rc` and a `&mut`, which lend their value's
/// descriptor as theirs.
public protocol DescriptorPointer {
    associatedtype Pointed
    var pointed: Pointed { get }
}

/// `os::fd::AsFd` of `Value`.
public protocol AsFdWitness {
    associatedtype Value
    static func asFd(_ value: Value) throws(Panic) -> ProcessBorrowedFd
}

/// `os::fd::AsRawFd` of `Value`.
public protocol AsRawFdWitness {
    associatedtype Value
    static func asRawFd(_ value: Value) throws(Panic) -> Int32
}

/// `os::fd::FromRawFd` of `Value`, handed the location of a call through a bound, which an impl
/// that tracks its caller reports and one that does not drops.
public protocol FromRawFdWitness {
    associatedtype Value
    static func fromRawFd(_ fd: Int32) throws(Panic) -> Value
    static func fromRawFd(_ fd: Int32, at location: Location) throws(Panic) -> Value
}

extension FromRawFdWitness {
    public static func fromRawFd(_ fd: Int32, at location: Location) throws(Panic) -> Value {
        try fromRawFd(fd)
    }
}

/// `os::fd::IntoRawFd` of `Value`.
public protocol IntoRawFdWitness {
    associatedtype Value
    static func intoRawFd(_ value: Value) throws(Panic) -> Int32
}

/// `io::IsTerminal` of `Value`.
public protocol IsTerminalWitness {
    associatedtype Value
    static func isTerminal(_ value: Value) throws(Panic) -> Swift.Bool
}

extension Box: DescriptorPointer {
    public var pointed: Subject { value }
}

extension Rc: DescriptorPointer {
    public var pointed: Subject { value }
}

extension MutRef: DescriptorPointer {
    public var pointed: Element { value }
}

extension Stdin: StandardDescriptor { public static var standardFd: Int32 { STDIN_FILENO } }
extension StdinLock: StandardDescriptor { public static var standardFd: Int32 { STDIN_FILENO } }
extension Stdout: StandardDescriptor { public static var standardFd: Int32 { STDOUT_FILENO } }
extension StdoutLock: StandardDescriptor { public static var standardFd: Int32 { STDOUT_FILENO } }
extension Stderr: StandardDescriptor { public static var standardFd: Int32 { STDERR_FILENO } }
extension StderrLock: StandardDescriptor { public static var standardFd: Int32 { STDERR_FILENO } }

/// The standard library's impls of the traits of descriptors.
public enum Descriptors {
    /// `from_raw_fd`'s check of the number, which `OwnedFd`'s makes at its caller and `File`'s, a
    /// pipe's and a `Stdio`'s at the library's line that calls it.
    static func checked(_ fd: Int32, at location: Location) throws(Panic) -> Int32 {
        if fd == -1 { try Panics.raise(displayed: Str("fd != -1"), at: location) }
        return fd
    }

    /// `isatty`, as `is_terminal` asks it.
    static func terminal(_ fd: Int32) -> Swift.Bool { isatty(fd) != 0 }

    public enum HeldAsFd<Held: DescriptorHolder>: AsFdWitness {
        public static func asFd(_ value: Held) throws(Panic) -> ProcessBorrowedFd { ProcessBorrowedFd(fd: value.fd) }
    }

    public enum HeldAsRawFd<Held: DescriptorHolder>: AsRawFdWitness {
        public static func asRawFd(_ value: Held) throws(Panic) -> Int32 { value.fd }
    }

    public enum HeldIntoRawFd<Held: DescriptorHolder>: IntoRawFdWitness {
        public static func intoRawFd(_ value: Held) throws(Panic) -> Int32 { value.fd }
    }

    public enum HeldIsTerminal<Held: DescriptorHolder>: IsTerminalWitness {
        public static func isTerminal(_ value: Held) throws(Panic) -> Swift.Bool { terminal(value.fd) }
    }

    /// `OwnedFd`'s `from_raw_fd`, which tracks its caller.
    public enum OwnedFromRawFd<Held: DescriptorHolder>: FromRawFdWitness {
        public static func fromRawFd(_ fd: Int32) throws(Panic) -> Held {
            try fromRawFd(fd, at: StdLocations.current.library.descriptorFromRawFd)
        }

        public static func fromRawFd(_ fd: Int32, at location: Location) throws(Panic) -> Held {
            Held(fd: try checked(fd, at: location))
        }
    }

    /// `File`'s `from_raw_fd`, which checks the number in `OwnedFd`'s, called from the library.
    public enum FileFromRawFd: FromRawFdWitness {
        public static func fromRawFd(_ fd: Int32) throws(Panic) -> FsFile {
            FsFile(fd: try checked(fd, at: StdLocations.current.library.fileFromRawFd))
        }
    }

    /// A pipe's end's and a `Stdio`'s, which check it in `FileDesc`'s.
    public enum PipeFromRawFd<Held: DescriptorHolder>: FromRawFdWitness {
        public static func fromRawFd(_ fd: Int32) throws(Panic) -> Held {
            Held(fd: try checked(fd, at: StdLocations.current.library.descriptorFromRawFd))
        }
    }

    public enum StdioFromRawFd: FromRawFdWitness {
        public static func fromRawFd(_ fd: Int32) throws(Panic) -> ProcessStdio {
            .owned(try checked(fd, at: StdLocations.current.library.descriptorFromRawFd))
        }
    }

    /// A `RawFd`'s own, which is the number.
    public enum NumberAsRawFd: AsRawFdWitness {
        public static func asRawFd(_ value: Int32) throws(Panic) -> Int32 { value }
    }

    public enum NumberFromRawFd: FromRawFdWitness {
        public static func fromRawFd(_ fd: Int32) throws(Panic) -> Int32 { fd }
    }

    public enum NumberIntoRawFd: IntoRawFdWitness {
        public static func intoRawFd(_ value: Int32) throws(Panic) -> Int32 { value }
    }

    public enum StandardAsFd<Stream: StandardDescriptor>: AsFdWitness {
        public static func asFd(_ value: Stream) throws(Panic) -> ProcessBorrowedFd { ProcessBorrowedFd(fd: Stream.standardFd) }
    }

    public enum StandardAsRawFd<Stream: StandardDescriptor>: AsRawFdWitness {
        public static func asRawFd(_ value: Stream) throws(Panic) -> Int32 { Stream.standardFd }
    }

    public enum StandardIsTerminal<Stream: StandardDescriptor>: IsTerminalWitness {
        public static func isTerminal(_ value: Stream) throws(Panic) -> Swift.Bool { terminal(Stream.standardFd) }
    }

    /// The impls of a box, an `Rc` and a `&mut`, which are those of what they point to.
    public enum PointedAsFd<Pointer: DescriptorPointer, Inner: AsFdWitness>: AsFdWitness where Inner.Value == Pointer.Pointed {
        public static func asFd(_ value: Pointer) throws(Panic) -> ProcessBorrowedFd { try Inner.asFd(value.pointed) }
    }

    public enum PointedAsRawFd<Pointer: DescriptorPointer, Inner: AsRawFdWitness>: AsRawFdWitness
    where Inner.Value == Pointer.Pointed {
        public static func asRawFd(_ value: Pointer) throws(Panic) -> Int32 { try Inner.asRawFd(value.pointed) }
    }

    /// `From` of one holder of a descriptor of another, which takes it over as it is.
    public enum Converted<Source: DescriptorHolder, Target: DescriptorHolder>: FromWitness {
        public typealias Value = Target

        public static func from(_ value: Source) throws(Panic) -> Target { Target(fd: value.fd) }
    }
}

extension FsFile: DescriptorHolder {}
