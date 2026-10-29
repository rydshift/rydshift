// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl IndexSet {
    /// `Foundation.IndexSet.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.IndexSet.shift(startingAt:by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shift(startingAt:by:)"))]
    pub fn shift(&mut self, integer: isize, delta: isize) {
        let _ = (integer, delta);
        match self.absent {}
    }

    /// `Foundation.IndexSet.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.IndexSet.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.InputStream`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.InputStream"))]
pub struct InputStream {
    pub(crate) absent: Absent,
}

impl Clone for InputStream {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InputStream {
    /// The value as a `Foundation.Stream`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_stream(&self) -> Stream {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.InputStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<InputStream> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &InputStream) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl InputStream {
    /// `Foundation.InputStream.hasBytesAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasBytesAvailable"))]
    pub fn has_bytes_available(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.InputStream.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> InputStream {
        let _ = data;
        platform.never()
    }

    /// `Foundation.InputStream.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> Option<InputStream> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.InputStream.init(fileAtPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileAtPath:)"))]
    pub fn with_file_at_path(platform: Platform, path: &str) -> Option<InputStream> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.InputStream.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> InputStream {
        platform.never()
    }
}

/// `Foundation.ListFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ListFormatter"))]
pub struct ListFormatter {
    pub(crate) absent: Absent,
}

impl Clone for ListFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ListFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.ListFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<ListFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ListFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl ListFormatter {
    /// `Foundation.ListFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.ListFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.itemFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemFormatter"))]
    pub fn item_formatter(&self) -> Option<Formatter> {
        match self.absent {}
    }

    /// Sets `Foundation.ListFormatter.itemFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemFormatter", set))]
    pub fn set_item_formatter(&self, value: Option<&Formatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.localizedString(byJoining:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(byJoining:)")
    )]
    pub fn localized_string(platform: Platform, strings: &[&str]) -> String {
        let _ = strings;
        platform.never()
    }

    /// `Foundation.ListFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from(&self, items: &[&NsObject]) -> Option<String> {
        let _ = items;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.string(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(for:)"))]
    pub fn string_for(&self, obj: Option<&NsObject>) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.ListFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<ListFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.ListFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ListFormatter {
        platform.never()
    }
}
