import Testing

@testable import RydshiftMirror

/// How Rust's `Debug` names the outcome of parsing `text` as `T`.
func integerParse<Number: FixedWidthInteger>(_ text: StaticString, _ type: Number.Type) -> Swift.String {
    switch Integer<Number>.fromStr(Str(text)) {
    case .ok(let value): return "Ok(\(value))"
    case .err(let error): return "Err(\(error.kind.name))"
    }
}

/// The bits a float parse gives, or the kind of its error.
func floatParse<Element: RustFloat>(_ text: StaticString, _ type: Element.Type) -> Swift.String {
    switch Floating<Element>.fromStr(Str(text)) {
    case .ok(let value): return "Ok(\(value.bits))"
    case .err(let error): return error.kind == .empty ? "Err(Empty)" : "Err(Invalid)"
    }
}

@Test(.stdLocations) func integersParseAsRustsDo() throws {
    #expect(integerParse("", Int8.self) == "Err(Empty)")
    #expect(integerParse("+", Int8.self) == "Err(InvalidDigit)")
    #expect(integerParse("-", Int8.self) == "Err(InvalidDigit)")
    #expect(integerParse("-0", Int8.self) == "Ok(0)")
    #expect(integerParse("+12", Int8.self) == "Ok(12)")
    #expect(integerParse("128", Int8.self) == "Err(PosOverflow)")
    #expect(integerParse("-128", Int8.self) == "Ok(-128)")
    #expect(integerParse("-129", Int8.self) == "Err(NegOverflow)")
    #expect(integerParse("999x", Int8.self) == "Err(PosOverflow)")
    #expect(integerParse("1x99", Int8.self) == "Err(InvalidDigit)")
    #expect(integerParse(" 1", Int8.self) == "Err(InvalidDigit)")
    #expect(integerParse("1_0", Int8.self) == "Err(InvalidDigit)")
    #expect(integerParse("-0", UInt8.self) == "Err(InvalidDigit)")
    #expect(integerParse("256", UInt8.self) == "Err(PosOverflow)")
    #expect(try Integer<UInt32>.fromStrRadix(Str("zz"), 36).okValue == 1295)
    #expect(try Integer<Int64>.fromStrRadix(Str("-ff"), 16).okValue == -255)
    #expect(try Integer<UInt8>.fromStrRadix(Str("G"), 16).errValue == ParseIntError(.invalidDigit))
    #expect(
        panicked { () throws(Panic) in try Integer<UInt8>.fromStrRadix(Str("1"), 37) }
            == "from_ascii_bytes_radix: radix must lie in the range `[2, 36]` - found 37")
}

@Test(.stdLocations) func floatsParseAsRustsDo() throws {
    #expect(floatParse("", Double.self) == "Err(Empty)")
    for invalid: StaticString in ["+", ".", "1e", "1e+", "e5", "infinit", "0x10", " 1"] {
        #expect(floatParse(invalid, Double.self) == "Err(Invalid)")
    }
    #expect(floatParse("1.", Double.self) == "Ok(4607182418800017408)")
    #expect(floatParse(".5", Double.self) == "Ok(4602678819172646912)")
    #expect(floatParse("1.e5", Double.self) == "Ok(4681608360884174848)")
    #expect(floatParse("inf", Double.self) == "Ok(9218868437227405312)")
    #expect(floatParse("-Infinity", Double.self) == "Ok(18442240474082181120)")
    #expect(floatParse("NaN", Double.self) == "Ok(9221120237041090560)")
    #expect(floatParse("-nan", Double.self) == "Ok(18444492273895866368)")
    #expect(floatParse("1e400", Double.self) == "Ok(9218868437227405312)")
    #expect(floatParse("-0", Double.self) == "Ok(9223372036854775808)")
    #expect(floatParse("2.5E-3", Double.self) == "Ok(4567911030049346683)")
    #expect(floatParse("123456789012345678901234567890", Double.self) == "Ok(5042042089369253694)")
    #expect(
        floatParse("1.000000000000000111022302462515654042363166809082031251", Double.self)
            == "Ok(4607182418800017409)")
    #expect(floatParse("16777217", Float.self) == "Ok(1266679808)")
    #expect(floatParse("3.4028236e38", Float.self) == "Ok(2139095040)")
    #expect(floatParse("1.17549435e-38", Float.self) == "Ok(8388608)")
    #expect(floatParse("-nan", Float.self) == "Ok(4290772992)")
}

@Test(.stdLocations) func boolsAndCharsParseAsRustsDo() throws {
    #expect(Boolean.fromStr(Str("true")).okValue == true)
    #expect(Boolean.fromStr(Str("True")).isOk == false)
    #expect(Char.fromStr(Str("é")).okValue == "é")
    #expect(Char.fromStr(Str("")).errValue == ParseCharError(.emptyString))
    #expect(Char.fromStr(Str("ab")).errValue == ParseCharError(.tooManyChars))
    let debugged = Argument { (formatter: Formatter) throws(Panic) in
        try ParseIntError.Debug.fmt(ParseIntError(.invalidDigit), formatter)
    }
    #expect(try text(Arguments([placeholder(0)], [debugged])) == "ParseIntError { kind: InvalidDigit }")
}
