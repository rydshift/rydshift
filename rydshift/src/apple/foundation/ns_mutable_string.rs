// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMutableString`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableString"))]
pub struct NsMutableString {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableString {
    /// The value as a `Foundation.NSString`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_string(&self) -> NsString {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableString> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableString) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableString {
    /// `Foundation.NSMutableString.replaceCharacters(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceCharacters(in:with:)"))]
    pub fn replace_characters(&self, range: NsRange, a_string: &str) {
        let _ = (range, a_string);
        match self.absent {}
    }

    /// `Foundation.NSMutableString.insert(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:at:)"))]
    pub fn insert(&self, a_string: &str, loc: isize) {
        let _ = (a_string, loc);
        match self.absent {}
    }

    /// `Foundation.NSMutableString.deleteCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteCharacters(in:)"))]
    pub fn delete_characters(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableString.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, a_string: &str) {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableString.setString(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setString(_:)"))]
    pub fn set_string(&self, a_string: &str) {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableString.replaceOccurrences(of:with:options:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceOccurrences(of:with:options:range:)")
    )]
    pub fn replace_occurrences(
        &self,
        target: &str,
        replacement: &str,
        options: NsStringCompareOptions,
        search_range: NsRange,
    ) -> isize {
        let _ = (target, replacement, options, search_range);
        match self.absent {}
    }

    /// `Foundation.NSMutableString.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, capacity: isize) -> NsMutableString {
        let _ = capacity;
        platform.never()
    }

    /// `Foundation.NSMutableString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, a_string: &NsString) -> NsMutableString {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSMutableString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableString {
        platform.never()
    }

    /// `Foundation.NSMutableString.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableString> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.NSMutableURLRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableURLRequest")
)]
pub struct NsMutableUrlRequest {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableUrlRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableUrlRequest {
    /// The value as a `Foundation.NSURLRequest`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_nsurl_request(&self) -> NsurlRequest {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableURLRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableUrlRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableUrlRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}
