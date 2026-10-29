//! What the fixtures call of Foundation's data types, which the generator leaves out since a
//! translation computes with Rust's own: bound by hand, so the fixtures hold the bindings'
//! machinery to Swift whatever the generator binds. Each field is private, so rustc does not take
//! a value of a type for one that cannot exist, and the code after one for unreachable.

use rydshift::apple::available::Since26_0;
use rydshift::apple::foundation::{
    ComparisonResult, NsObject, NsRange, NsStringCompareOptions, TimeZone,
};
use rydshift::apple::host::{Absent, Error, Platform};

/// `Foundation.NSString`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct NsString {
    absent: Absent,
}

impl Clone for NsString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsString {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> NsString {
        let _ = string;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsString> {
        let _ = object;
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsString) -> bool {
        let _ = other;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uppercased"))]
    pub fn uppercased(&self) -> String {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(separatedBy:)"))]
    pub fn components_separated_by(&self, separator: &str) -> Vec<String> {
        let _ = separator;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:)"))]
    pub fn compare_options(&self, string: &str, mask: NsStringCompareOptions) -> ComparisonResult {
        let _ = (string, mask);
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:)"))]
    pub fn range_of(&self, search: &str) -> NsRange {
        let _ = search;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(to:)"))]
    pub fn substring_to(&self, to: isize) -> String {
        let _ = to;
        match self.absent {}
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "path(withComponents:)")
    )]
    pub fn path(platform: Platform, components: &[&str]) -> String {
        let _ = components;
        platform.never()
    }
}

/// `Foundation.NSMutableString`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableString"))]
pub struct NsMutableString {
    absent: Absent,
}

impl NsMutableString {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableString {
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_string(&self) -> NsString {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableString> {
        let _ = object;
        None
    }
}

/// The text of the program's temporary directory: `NSTemporaryDirectory()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSTemporaryDirectory()")
)]
pub fn ns_temporary_directory(platform: Platform) -> String {
    platform.never()
}

/// `Foundation.NSTimeZone`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSTimeZone"))]
pub struct NsTimeZone {
    absent: Absent,
}

impl NsTimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> TimeZone {
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default", set))]
    pub fn set_default(platform: Platform, value: &TimeZone) {
        let _ = value;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(platform: Platform, name: &str) -> Option<NsTimeZone> {
        let _ = name;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.NSRegularExpression.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRegularExpressionOptions(pub usize);

/// `Foundation.NSRegularExpression.MatchingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.MatchingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRegularExpressionMatchingOptions(pub usize);

/// `Foundation.NSRegularExpression`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSRegularExpression")
)]
pub struct NsRegularExpression {
    absent: Absent,
}

impl NsRegularExpression {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pattern:options:)", throws)
    )]
    pub fn with_pattern_options(
        platform: Platform,
        pattern: &str,
        options: NsRegularExpressionOptions,
    ) -> Result<NsRegularExpression, Error> {
        let _ = (pattern, options);
        platform.never()
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "numberOfMatches(in:options:range:)")
    )]
    pub fn number_of_matches(
        &self,
        string: &str,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
    ) -> isize {
        let _ = (string, options, range);
        match self.absent {}
    }
}

/// `Foundation.NSData.Base64EncodingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.Base64EncodingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataBase64EncodingOptions(pub usize);

/// `Foundation.NSData.Base64DecodingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.Base64DecodingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataBase64DecodingOptions(pub usize);

/// `Foundation.NSData`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSData"))]
pub struct NsData {
    absent: Absent,
}

impl NsData {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> NsData {
        let _ = data;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded(
        platform: Platform,
        text: &str,
        options: NsDataBase64DecodingOptions,
    ) -> Option<NsData> {
        let _ = (text, options);
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "base64EncodedString(options:)")
    )]
    pub fn base64_encoded_string(&self, options: NsDataBase64EncodingOptions) -> String {
        let _ = options;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedData(options:)"))]
    pub fn base64_encoded_data(&self, options: NsDataBase64EncodingOptions) -> Vec<u8> {
        let _ = options;
        match self.absent {}
    }
}

/// `Foundation.URL.DirectoryHint`, of the cases the fixtures hand over.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.URL.DirectoryHint"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UrlDirectoryHint {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "isDirectory"))]
    IsDirectory,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notDirectory"))]
    NotDirectory,
}

/// `Foundation.URL`, of a file's path.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URL"))]
pub struct FileUrl {
    absent: Absent,
}

impl FileUrl {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(filePath:directoryHint:relativeTo:)")
    )]
    pub fn with_file_path(
        platform: Platform,
        path: &str,
        hint: UrlDirectoryHint,
        base: Option<&FileUrl>,
    ) -> FileUrl {
        let _ = (path, hint, base);
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDirectoryPath"))]
    pub fn has_directory_path(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.URLComponents`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLComponents"))]
pub struct UrlComponents {
    absent: Absent,
}

impl UrlComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> Option<UrlComponents> {
        let _ = string;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> Option<String> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host", set))]
    pub fn set_host(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.NSDateComponents`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDateComponents"))]
pub struct NsDateComponents {
    absent: Absent,
}

impl NsDateComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDateComponents {
        platform.never()
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn is_repeated_day(&self, since: Since26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            set,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_is_repeated_day(&self, since: Since26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}
