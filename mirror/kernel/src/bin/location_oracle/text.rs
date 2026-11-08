/// The oracle field of a text site.
pub(super) fn field(name: &str) -> Option<&'static str> {
    match name {
        "charToDigitRadix" => Some("text.charToDigitRadix"),
        "charFromDigitRadix" => Some("text.charFromDigitRadix"),
        "strSplitAt" => Some("text.strSplitAt"),
        "debugMap" => Some("text.debugMap"),
        "printStdout" => Some("text.printStdout"),
        "printStderr" => Some("text.printStderr"),
        "stringFormat" => Some("text.stringFormat"),
        "stringDisplay" => Some("text.stringDisplay"),
        "debugStructFieldsFinish" => Some("text.debugStructFieldsFinish"),
        "printFormatterError" => Some("text.printFormatterError"),
        "ioWriteAllSlice" => Some("text.ioWriteAllSlice"),
        "ioWriteFmtFormatterError" => Some("text.ioWriteFmtFormatterError"),
        _ => None,
    }
}
