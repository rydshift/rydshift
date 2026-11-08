/// `impl fmt::Write for String`: `write_str` and `write_char` push onto the text, which never
/// fails but panics as a growth past `isize::MAX` bytes does, and `write_fmt` is the trait's
/// default, the arguments written through them.
extension RustString: FormatSink {
    public func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        try pushStr(text)
        return .ok(())
    }

    public func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try push(character)
        return .ok(())
    }

    public func writeFmt(_ arguments: Arguments) throws(Panic) -> FmtResult {
        try arguments.write(to: self)
    }
}

extension RustString {
    /// `impl fmt::Write for String`, named as a witness when a generic call uses the impl.
    public enum FmtWrite: FmtWriteWitness {
        public typealias Value = RustString

        public static func writeStr(_ writer: MutRef<RustString>, _ text: Str) throws(Panic) -> FmtResult {
            try writer.value.writeStr(text)
        }

        public static func writeChar(
            _ writer: MutRef<RustString>, _ character: Unicode.Scalar
        ) throws(Panic) -> FmtResult {
            try writer.value.writeChar(character)
        }

        public static func writeFmt(
            _ writer: MutRef<RustString>, _ arguments: Arguments
        ) throws(Panic) -> FmtResult {
            try writer.value.writeFmt(arguments)
        }
    }
}
