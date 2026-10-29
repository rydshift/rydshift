// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsData {
    /// `Foundation.NSData.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSData.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSData.regions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "regions"))]
    pub fn regions(&self) -> Vec<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.NSData.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, position: isize) -> u8 {
        let _ = position;
        match self.absent {}
    }

    /// `Foundation.NSData.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSData.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsData> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSData.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSData.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other: &[u8]) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSData.subdata(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subdata(with:)"))]
    pub fn subdata(&self, range: NsRange) -> Vec<u8> {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSData.write(toFile:atomically:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(toFile:atomically:)"))]
    pub fn write_to_file_atomically(&self, path: &str, use_auxiliary_file: bool) -> bool {
        let _ = (path, use_auxiliary_file);
        match self.absent {}
    }
}

impl NsData {
    /// `Foundation.NSData.write(to:atomically:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:atomically:)"))]
    pub fn write_to_atomically(&self, url: &Url, atomically: bool) -> bool {
        let _ = (url, atomically);
        match self.absent {}
    }

    /// `Foundation.NSData.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, path: &str) -> Option<NsData> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSData.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsData> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSData.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> NsData {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsData {
        platform.never()
    }

    /// `Foundation.NSData.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSData.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSDecimalNumberHandler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDecimalNumberHandler")
)]
pub struct NsDecimalNumberHandler {
    pub(crate) absent: Absent,
}

impl Clone for NsDecimalNumberHandler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDecimalNumberHandler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDecimalNumberHandler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDecimalNumberHandler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDecimalNumberHandler) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDecimalNumberHandler {
    /// `Foundation.NSDecimalNumberHandler.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsDecimalNumberHandler {
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDecimalNumberHandler> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDecimalNumberHandler {
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumberHandler.scale()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale()"))]
    pub fn scale(&self) -> i16 {
        match self.absent {}
    }
}
