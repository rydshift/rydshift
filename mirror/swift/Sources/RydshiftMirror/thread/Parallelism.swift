#if canImport(Darwin)
    import Darwin
#endif

#if canImport(Darwin)
    extension Threads {
        /// `thread::available_parallelism`, as Rust's asks an Apple system: the processors online,
        /// the system's error where it cannot tell, and Rust's `UNKNOWN_THREAD_COUNT` where it
        /// counts none.
        public static func availableParallelism() -> RustResult<Swift.UInt, IoError> {
            switch sysconf(Int32(_SC_NPROCESSORS_ONLN)) {
            case -1:
                return .err(IoError(code: errno))
            case 0:
                return .err(IoError.unknownThreadCount)
            case let count:
                return .ok(Swift.UInt(bitPattern: count))
            }
        }
    }
#endif

extension ThreadId {
    /// `ThreadId::as_u64`: the thread's number, which is never zero.
    public func asU64() -> Swift.UInt64 {
        value
    }
}
