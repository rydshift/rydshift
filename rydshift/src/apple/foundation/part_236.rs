// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl RunLoopSchedulerTimeTypeStride {
    /// `Foundation.RunLoop.SchedulerTimeType.Stride.nanoseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "nanoseconds(_:)"))]
    pub fn nanoseconds(platform: Platform, ns: isize) -> RunLoopSchedulerTimeTypeStride {
        let _ = ns;
        platform.never()
    }
}

/// `Foundation.Scanner`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Scanner"))]
pub struct Scanner {
    absent: Absent,
}

impl Clone for Scanner {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Scanner {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Scanner`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Scanner> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Scanner) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Scanner {
    /// `Foundation.Scanner.scanInt(representation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanInt(representation:)"))]
    pub fn scan_int(&self, representation: ScannerNumberRepresentation) -> Option<isize> {
        let _ = representation;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanInt32(representation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanInt32(representation:)"))]
    pub fn scan_int32(&self, representation: ScannerNumberRepresentation) -> Option<i32> {
        let _ = representation;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanInt64(representation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanInt64(representation:)"))]
    pub fn scan_int64(&self, representation: ScannerNumberRepresentation) -> Option<i64> {
        let _ = representation;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanUInt64(representation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanUInt64(representation:)"))]
    pub fn scan_u_int64(&self, representation: ScannerNumberRepresentation) -> Option<u64> {
        let _ = representation;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanFloat(representation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanFloat(representation:)"))]
    pub fn scan_float(&self, representation: ScannerNumberRepresentation) -> Option<f32> {
        let _ = representation;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanDouble(representation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanDouble(representation:)"))]
    pub fn scan_double(&self, representation: ScannerNumberRepresentation) -> Option<f64> {
        let _ = representation;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanDecimal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanDecimal()"))]
    pub fn scan_decimal(&self) -> Option<Decimal> {
        match self.absent {}
    }

    /// `Foundation.Scanner.scanString(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanString(_:)"))]
    pub fn scan_string(&self, search_string: &str) -> Option<String> {
        let _ = search_string;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanCharacters(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanCharacters(from:)"))]
    pub fn scan_characters(&self, set: &CharacterSet) -> Option<String> {
        let _ = set;
        match self.absent {}
    }

    /// `Foundation.Scanner.scanUpToString(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanUpToString(_:)"))]
    pub fn scan_up_to_string(&self, substring: &str) -> Option<String> {
        let _ = substring;
        match self.absent {}
    }
}

impl Scanner {
    /// `Foundation.Scanner.scanUpToCharacters(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scanUpToCharacters(from:)"))]
    pub fn scan_up_to_characters(&self, set: &CharacterSet) -> Option<String> {
        let _ = set;
        match self.absent {}
    }

    /// `Foundation.Scanner.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Scanner.charactersToBeSkipped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "charactersToBeSkipped"))]
    pub fn characters_to_be_skipped(&self) -> Option<CharacterSet> {
        match self.absent {}
    }

    /// Sets `Foundation.Scanner.charactersToBeSkipped`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "charactersToBeSkipped", set)
    )]
    pub fn set_characters_to_be_skipped(&self, value: Option<&CharacterSet>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Scanner.caseSensitive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "caseSensitive"))]
    pub fn case_sensitive(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.Scanner.caseSensitive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "caseSensitive", set))]
    pub fn set_case_sensitive(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Scanner.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> Scanner {
        let _ = string;
        platform.never()
    }

    /// `Foundation.Scanner.isAtEnd`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAtEnd"))]
    pub fn is_at_end(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Scanner.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Scanner {
        platform.never()
    }
}

/// `Foundation.Scanner.NumberRepresentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Scanner.NumberRepresentation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScannerNumberRepresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decimal"))]
    Decimal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hexadecimal"))]
    Hexadecimal,
}
