// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.IndexSet.Index`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.IndexSet.Index")
)]
pub struct IndexSetIndex {
    pub(crate) absent: Absent,
}

impl Clone for IndexSetIndex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IndexSetIndex {
    /// `Foundation.IndexSet.Index.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.IndexSet.RangeView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.IndexSet.RangeView")
)]
pub struct IndexSetRangeView {
    pub(crate) absent: Absent,
}

impl Clone for IndexSetRangeView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IndexSetRangeView {
    /// `Foundation.IndexSet.RangeView.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.RangeView.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.RangeView.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.IndexSet.RangeView.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }
}

/// `Foundation.InlinePresentationIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.InlinePresentationIntent", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InlinePresentationIntent(pub usize);

impl InlinePresentationIntent {
    /// `Foundation.InlinePresentationIntent.emphasized`.
    pub const EMPHASIZED: InlinePresentationIntent = InlinePresentationIntent(1);

    /// `Foundation.InlinePresentationIntent.stronglyEmphasized`.
    pub const STRONGLY_EMPHASIZED: InlinePresentationIntent = InlinePresentationIntent(2);

    /// `Foundation.InlinePresentationIntent.code`.
    pub const CODE: InlinePresentationIntent = InlinePresentationIntent(4);

    /// `Foundation.InlinePresentationIntent.strikethrough`.
    pub const STRIKETHROUGH: InlinePresentationIntent = InlinePresentationIntent(32);

    /// `Foundation.InlinePresentationIntent.softBreak`.
    pub const SOFT_BREAK: InlinePresentationIntent = InlinePresentationIntent(64);

    /// `Foundation.InlinePresentationIntent.lineBreak`.
    pub const LINE_BREAK: InlinePresentationIntent = InlinePresentationIntent(128);

    /// `Foundation.InlinePresentationIntent.inlineHTML`.
    pub const INLINE_HTML: InlinePresentationIntent = InlinePresentationIntent(256);

    /// `Foundation.InlinePresentationIntent.blockHTML`.
    pub const BLOCK_HTML: InlinePresentationIntent = InlinePresentationIntent(512);
}

impl std::ops::BitOr for InlinePresentationIntent {
    type Output = InlinePresentationIntent;

    fn bitor(self, other: InlinePresentationIntent) -> InlinePresentationIntent {
        InlinePresentationIntent(self.0 | other.0)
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
