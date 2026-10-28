// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.pow(_:_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "Foundation.pow(_:_:)"))]
pub fn pow(platform: Platform, x: &Decimal, y: isize) -> Decimal {
    let _ = (x, y);
    platform.never()
}

/// `Foundation.NSLocalizedString(_:tableName:bundle:value:comment:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSLocalizedString(_:tableName:bundle:value:comment:)"
    )
)]
pub fn ns_localized_string(
    platform: Platform,
    key: &str,
    table_name: Option<&str>,
    bundle: &Bundle,
    value: &str,
    comment: &str,
) -> String {
    let _ = (key, table_name, bundle, value, comment);
    platform.never()
}

/// `Foundation.NSEqualRanges(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSEqualRanges(_:_:)")
)]
pub fn ns_equal_ranges(platform: Platform, range_1: NsRange, range_2: NsRange) -> bool {
    let _ = (range_1, range_2);
    platform.never()
}

/// `Foundation.NSIntersectionRange(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSIntersectionRange(_:_:)")
)]
pub fn ns_intersection_range(platform: Platform, range_1: NsRange, range_2: NsRange) -> NsRange {
    let _ = (range_1, range_2);
    platform.never()
}

/// `Foundation.NSLocationInRange(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSLocationInRange(_:_:)")
)]
pub fn ns_location_in_range(platform: Platform, loc: isize, range: NsRange) -> bool {
    let _ = (loc, range);
    platform.never()
}

/// `Foundation.NSMakeRange(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSMakeRange(_:_:)")
)]
pub fn ns_make_range(platform: Platform, loc: isize, len: isize) -> NsRange {
    let _ = (loc, len);
    platform.never()
}

/// `Foundation.NSMaxRange(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "Foundation.NSMaxRange(_:)"))]
pub fn ns_max_range(platform: Platform, range: NsRange) -> isize {
    let _ = range;
    platform.never()
}

/// `Foundation.NSRangeFromString(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSRangeFromString(_:)")
)]
pub fn ns_range_from_string(platform: Platform, a_string: &str) -> NsRange {
    let _ = a_string;
    platform.never()
}

/// `Foundation.NSStringFromRange(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSStringFromRange(_:)")
)]
pub fn ns_string_from_range(platform: Platform, range: NsRange) -> String {
    let _ = range;
    platform.never()
}

/// `Foundation.NSUnionRange(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSUnionRange(_:_:)")
)]
pub fn ns_union_range(platform: Platform, range_1: NsRange, range_2: NsRange) -> NsRange {
    let _ = (range_1, range_2);
    platform.never()
}

/// `Foundation.NSFullUserName()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSFullUserName()")
)]
pub fn ns_full_user_name(platform: Platform) -> String {
    platform.never()
}

/// `Foundation.NSHomeDirectory()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSHomeDirectory()")
)]
pub fn ns_home_directory(platform: Platform) -> String {
    platform.never()
}

/// `Foundation.NSHomeDirectoryForUser(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSHomeDirectoryForUser(_:)")
)]
pub fn ns_home_directory_for_user(platform: Platform, user_name: Option<&str>) -> Option<String> {
    let _ = user_name;
    platform.never()
}

/// `Foundation.NSOpenStepRootDirectory()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSOpenStepRootDirectory()")
)]
pub fn ns_open_step_root_directory(platform: Platform) -> String {
    platform.never()
}

/// `Foundation.NSSearchPathForDirectoriesInDomains(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSearchPathForDirectoriesInDomains(_:_:_:)")
)]
pub fn ns_search_path_for_directories_in_domains(
    platform: Platform,
    directory: FileManagerSearchPathDirectory,
    domain_mask: FileManagerSearchPathDomainMask,
    expand_tilde: bool,
) -> Vec<String> {
    let _ = (directory, domain_mask, expand_tilde);
    platform.never()
}

/// `Foundation.NSTemporaryDirectory()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSTemporaryDirectory()")
)]
pub fn ns_temporary_directory(platform: Platform) -> String {
    platform.never()
}

/// `Foundation.NSUserName()`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "Foundation.NSUserName()"))]
pub fn ns_user_name(platform: Platform) -> String {
    platform.never()
}

/// `Foundation.NSContainsRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSContainsRect(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_contains_rect(platform: Platform, a_rect: CgRect, b_rect: CgRect) -> bool {
    let _ = (a_rect, b_rect);
    platform.never()
}

/// `Foundation.NSEdgeInsetsEqual(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEdgeInsetsEqual(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_edge_insets_equal(
    platform: Platform,
    a_insets: NsEdgeInsets,
    b_insets: NsEdgeInsets,
) -> bool {
    let _ = (a_insets, b_insets);
    platform.never()
}

/// `Foundation.NSEdgeInsetsMake(_:_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEdgeInsetsMake(_:_:_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_edge_insets_make(
    platform: Platform,
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
) -> NsEdgeInsets {
    let _ = (top, left, bottom, right);
    platform.never()
}
