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
