// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSHFSTypeOfFile(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSHFSTypeOfFile(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn nshfs_type_of_file(platform: Platform, full_file_path: Option<&str>) -> Option<String> {
    let _ = full_file_path;
    platform.never()
}
