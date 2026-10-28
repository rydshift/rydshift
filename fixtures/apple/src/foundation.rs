//! The Foundation the fixtures call, written as bindings: each type a struct with an attribute
//! that says what it is in Swift, and each member a function whose body runs nothing natively.

use std::marker::PhantomData;

use rydshift::apple::host::{Absent, Error, MainThread, Platform};

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSObject"))]
pub struct NsObject {
    absent: Absent,
}

impl NsObject {
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn as_number(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn as_string(&self) -> Option<NsString> {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct NsString {
    absent: Absent,
}

impl NsString {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn new(platform: Platform, string: &str) -> NsString {
        let _ = string;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> usize {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uppercased"))]
    pub fn uppercased(&self) -> String {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(separatedBy:)"))]
    pub fn components(&self, separator: &str) -> Vec<String> {
        let _ = separator;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other: &str) -> Order {
        let _ = other;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:)"))]
    pub fn compare_with(&self, other: &str, options: CompareOptions) -> Order {
        let _ = (other, options);
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:)"))]
    pub fn range_of(&self, searched: &str) -> NsRange {
        let _ = searched;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(to:)"))]
    pub fn substring_to(&self, index: usize) -> String {
        let _ = index;
        match self.absent {}
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "path(withComponents:)")
    )]
    pub fn path_with_components(platform: Platform, components: &[&str]) -> String {
        let _ = components;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsString) -> bool {
        let _ = other;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn as_mutable(&self) -> Option<NsMutableString> {
        match self.absent {}
    }
}

impl Clone for NsString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableString"))]
pub struct NsMutableString {
    absent: Absent,
}

impl NsMutableString {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn new(platform: Platform, string: &str) -> NsMutableString {
        let _ = string;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, appended: &str) {
        let _ = appended;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_string(&self) -> NsString {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSNumber"))]
pub struct NsNumber {
    absent: Absent,
}

impl NsNumber {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn new(platform: Platform, value: isize) -> NsNumber {
        let _ = value;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn of_float(platform: Platform, value: f64) -> NsNumber {
        let _ = value;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_object(&self) -> NsObject {
        match self.absent {}
    }
}

/// How one text orders against another.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.ComparisonResult"))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "orderedAscending"))]
    Ascending,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "orderedSame"))]
    Same,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "orderedDescending"))]
    Descending,
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.CompareOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CompareOptions(pub usize);

impl CompareOptions {
    pub const CASE_INSENSITIVE: CompareOptions = CompareOptions(1);
}

#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSRange"))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NsRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "location"))]
    pub location: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "length"))]
    pub length: isize,
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URL"))]
pub struct Url {
    absent: Absent,
}

impl Url {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn parse(platform: Platform, string: &str) -> Option<Url> {
        let _ = (platform, string);
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "host()"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponents"))]
    pub fn path_components(&self) -> Vec<String> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastPathComponent"))]
    pub fn last_path_component(&self) -> String {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSData"))]
pub struct NsData {
    absent: Absent,
}

impl NsData {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn new(platform: Platform, bytes: &[u8]) -> NsData {
        let _ = bytes;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:)"))]
    pub fn from_base64(platform: Platform, text: &str) -> Option<NsData> {
        let _ = (platform, text);
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> usize {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedString()"))]
    pub fn base64_encoded_string(&self) -> String {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedData()"))]
    pub fn base64_encoded_data(&self) -> Vec<u8> {
        match self.absent {}
    }
}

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
    pub fn new(
        platform: Platform,
        pattern: &str,
        options: RegexOptions,
    ) -> Result<NsRegularExpression, Error> {
        let _ = (pattern, options);
        platform.never()
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "numberOfMatches(in:options:range:)")
    )]
    pub fn number_of_matches(&self, text: &str, options: MatchingOptions, range: NsRange) -> usize {
        let _ = (text, options, range);
        match self.absent {}
    }
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RegexOptions(pub usize);

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.MatchingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatchingOptions(pub usize);

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ProcessInfo"))]
pub struct ProcessInfo {
    absent: Absent,
}

impl ProcessInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "processInfo"))]
    pub fn current(platform: Platform) -> ProcessInfo {
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "processorCount"))]
    pub fn processor_count(&self) -> isize {
        match self.absent {}
    }
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSTemporaryDirectory()")
)]
pub fn temporary_directory(platform: Platform) -> String {
    platform.never()
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.TimeZone"))]
pub struct TimeZone {
    absent: Absent,
}

impl TimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn new(platform: Platform, identifier: &str) -> Option<TimeZone> {
        let _ = (platform, identifier);
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSTimeZone"))]
pub struct NsTimeZone {
    absent: Absent,
}

impl NsTimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn named(platform: Platform, name: &str) -> Option<NsTimeZone> {
        let _ = (platform, name);
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default_zone(platform: Platform) -> TimeZone {
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default", set))]
    pub fn set_default_zone(platform: Platform, zone: &TimeZone) {
        let _ = zone;
        platform.never()
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Locale"))]
pub struct Locale {
    absent: Absent,
}

impl Locale {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn new(platform: Platform, identifier: &str) -> Locale {
        let _ = identifier;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NumberFormatter"))]
pub struct NumberFormatter {
    absent: Absent,
}

impl NumberFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NumberFormatter {
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, locale: &Locale) {
        let _ = locale;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberStyle"))]
    pub fn number_style(&self) -> Style {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberStyle", set))]
    pub fn set_number_style(&self, style: Style) {
        let _ = style;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roundingMode", set))]
    pub fn set_rounding_mode(&self, mode: RoundingMode) {
        let _ = mode;
        match self.absent {}
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumFractionDigits", set)
    )]
    pub fn set_maximum_fraction_digits(&self, digits: isize) {
        let _ = digits;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from(&self, number: &NsNumber) -> Option<String> {
        let _ = number;
        match self.absent {}
    }
}

/// The styles of `NumberFormatter` the fixtures use: not every one, so one the platform gives
/// beyond them has no variant.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.NumberFormatter.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decimal"))]
    Decimal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "spellOut"))]
    SpellOut,
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NumberFormatter.RoundingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RoundingMode(pub usize);

impl RoundingMode {
    pub const HALF_UP: RoundingMode = RoundingMode(6);
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.IndexPath"))]
pub struct IndexPath {
    absent: Absent,
}

impl IndexPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(indexes:)"))]
    pub fn new(platform: Platform, indexes: &[isize]) -> IndexPath {
        let _ = indexes;
        platform.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> usize {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, position: isize) -> isize {
        let _ = position;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)", set))]
    pub fn set(&mut self, position: isize, index: isize) {
        let _ = (position, index);
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLComponents"))]
pub struct UrlComponents {
    absent: Absent,
}

impl UrlComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn parse(platform: Platform, string: &str) -> Option<UrlComponents> {
        let _ = (platform, string);
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host", set))]
    pub fn set_host(&mut self, host: Option<&str>) {
        let _ = host;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> Option<String> {
        match self.absent {}
    }
}

/// A class of the main actor: no thread but the one that made it holds one.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UndoManager", main_actor)
)]
pub struct UndoManager {
    absent: Absent,
    local: PhantomData<*const ()>,
}

impl UndoManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UndoManager {
        main.never()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingLevel"))]
    pub fn grouping_level(&self) -> isize {
        let _ = self.local;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canUndo"))]
    pub fn can_undo(&self) -> bool {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginUndoGrouping()"))]
    pub fn begin_undo_grouping(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endUndoGrouping()"))]
    pub fn end_undo_grouping(&self) {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in its 26.0.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "macOS 26.0, iOS 26.0, macCatalyst 26.0")
)]
#[derive(Clone, Copy)]
pub struct Since26 {
    absent: Absent,
}

impl Since26 {
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<Since26> {
        let _ = platform;
        None
    }
}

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
    pub fn is_repeated_day(&self, since: Since26) -> bool {
        match since.absent {}
    }

    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            set,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_is_repeated_day(&self, since: Since26, repeated: bool) {
        let _ = (since, repeated);
        match self.absent {}
    }
}
