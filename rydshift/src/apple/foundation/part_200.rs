// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsProxy {
    /// `Foundation.NSProxy.alloc()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "alloc()"))]
    pub fn alloc(platform: Platform) -> NsProxy {
        platform.never()
    }

    /// `Foundation.NSProxy.dealloc()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dealloc()"))]
    pub fn dealloc(&self) {
        match self.absent {}
    }

    /// `Foundation.NSProxy.finalize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finalize()"))]
    pub fn finalize(&self) {
        match self.absent {}
    }

    /// `Foundation.NSProxy.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSProxy.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSProxy.isEqual(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isEqual(_:)", module = "ObjectiveC")
    )]
    pub fn is_equal(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSProxy.hash`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hash", module = "ObjectiveC")
    )]
    pub fn hash_(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSProxy.self()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "self()", module = "ObjectiveC")
    )]
    pub fn self_(&self) -> NsProxy {
        match self.absent {}
    }

    /// `Foundation.NSProxy.isProxy()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isProxy()", module = "ObjectiveC")
    )]
    pub fn is_proxy(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.NSPurgeableData`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSPurgeableData"))]
pub struct NsPurgeableData {
    pub(crate) absent: Absent,
}

impl Clone for NsPurgeableData {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPurgeableData {
    /// The value as a `Foundation.NSMutableData`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_mutable_data(&self) -> NsMutableData {
        match self.absent {}
    }

    /// The value as a `Foundation.NSData`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_data(&self) -> NsData {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPurgeableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPurgeableData> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPurgeableData) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPurgeableData {
    /// `Foundation.NSPurgeableData.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, capacity: isize) -> Option<NsPurgeableData> {
        let _ = capacity;
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(length:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(length:)"))]
    pub fn with_length(platform: Platform, length: isize) -> Option<NsPurgeableData> {
        let _ = length;
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsPurgeableData> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(contentsOfFile:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOfFile:options:)", throws)
    )]
    pub fn with_contents_of_file_options(
        platform: Platform,
        path: &str,
        read_options_mask: NsDataReadingOptions,
    ) -> Result<NsPurgeableData, Error> {
        let _ = (path, read_options_mask);
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(contentsOf:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:)", throws)
    )]
    pub fn with_contents_of_options(
        platform: Platform,
        url: &Url,
        read_options_mask: NsDataReadingOptions,
    ) -> Result<NsPurgeableData, Error> {
        let _ = (url, read_options_mask);
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, path: &str) -> Option<NsPurgeableData> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsPurgeableData> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> NsPurgeableData {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options(
        platform: Platform,
        base_64_string: &str,
        options: NsDataBase64DecodingOptions,
    ) -> Option<NsPurgeableData> {
        let _ = (base_64_string, options);
        platform.never()
    }

    /// `Foundation.NSPurgeableData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPurgeableData {
        platform.never()
    }
}

impl NsPurgeableData {
    /// `Foundation.NSPurgeableData.beginContentAccess()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginContentAccess()"))]
    pub fn begin_content_access(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSPurgeableData.endContentAccess()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endContentAccess()"))]
    pub fn end_content_access(&self) {
        match self.absent {}
    }

    /// `Foundation.NSPurgeableData.discardContentIfPossible()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discardContentIfPossible()"))]
    pub fn discard_content_if_possible(&self) {
        match self.absent {}
    }

    /// `Foundation.NSPurgeableData.isContentDiscarded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isContentDiscarded()"))]
    pub fn is_content_discarded(&self) -> bool {
        match self.absent {}
    }
}
