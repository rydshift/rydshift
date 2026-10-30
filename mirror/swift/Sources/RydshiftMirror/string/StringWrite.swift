/// `impl fmt::Write for String`: `write_str` and `write_char` push onto the text, which never
/// fails, and `write_fmt` is the trait's default, the arguments written through them.
extension RustString: FormatSink {
    public func write(_ bytes: ArraySlice<UInt8>) throws(Panic) -> Swift.Bool {
        self.bytes.append(contentsOf: bytes)
        return true
    }

    public func writeStr(_ text: Str) -> FmtResult {
        pushStr(text)
        return .ok(())
    }

    public func writeChar(_ character: Unicode.Scalar) -> FmtResult {
        push(character)
        return .ok(())
    }

    public func writeFmt(_ arguments: Arguments) throws(Panic) -> FmtResult {
        try arguments.write(to: self)
    }
}
