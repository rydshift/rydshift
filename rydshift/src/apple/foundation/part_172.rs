// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableData {
    /// `Foundation.NSMutableData.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableData.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", set))]
    pub fn set_length(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableData.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, other: &[u8]) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSMutableData.increaseLength(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "increaseLength(by:)"))]
    pub fn increase_length(&self, extra_length: isize) {
        let _ = extra_length;
        match self.absent {}
    }

    /// `Foundation.NSMutableData.resetBytes(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetBytes(in:)"))]
    pub fn reset_bytes(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableData.setData(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setData(_:)"))]
    pub fn set_data(&self, data: &[u8]) {
        let _ = data;
        match self.absent {}
    }

    /// `Foundation.NSMutableData.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, capacity: isize) -> Option<NsMutableData> {
        let _ = capacity;
        platform.never()
    }

    /// `Foundation.NSMutableData.init(length:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(length:)"))]
    pub fn with_length(platform: Platform, length: isize) -> Option<NsMutableData> {
        let _ = length;
        platform.never()
    }

    /// `Foundation.NSMutableData.decompress(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decompress(using:)", throws))]
    pub fn decompress(&self, algorithm: NsDataCompressionAlgorithm) -> Result<(), Error> {
        let _ = algorithm;
        match self.absent {}
    }

    /// `Foundation.NSMutableData.compress(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compress(using:)", throws))]
    pub fn compress(&self, algorithm: NsDataCompressionAlgorithm) -> Result<(), Error> {
        let _ = algorithm;
        match self.absent {}
    }
}

impl NsMutableData {
    /// `Foundation.NSMutableData.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableData> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableData.init(contentsOfFile:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOfFile:options:)", throws)
    )]
    pub fn with_contents_of_file_options(
        platform: Platform,
        path: &str,
        read_options_mask: NsDataReadingOptions,
    ) -> Result<NsMutableData, Error> {
        let _ = (path, read_options_mask);
        platform.never()
    }

    /// `Foundation.NSMutableData.init(contentsOf:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:)", throws)
    )]
    pub fn with_contents_of_options(
        platform: Platform,
        url: &Url,
        read_options_mask: NsDataReadingOptions,
    ) -> Result<NsMutableData, Error> {
        let _ = (url, read_options_mask);
        platform.never()
    }

    /// `Foundation.NSMutableData.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, path: &str) -> Option<NsMutableData> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSMutableData.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsMutableData> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSMutableData.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> NsMutableData {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSMutableData.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options(
        platform: Platform,
        base_64_string: &str,
        options: NsDataBase64DecodingOptions,
    ) -> Option<NsMutableData> {
        let _ = (base_64_string, options);
        platform.never()
    }

    /// `Foundation.NSMutableData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableData {
        platform.never()
    }
}

/// `Foundation.NSMutableDictionary`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableDictionary")
)]
pub struct NsMutableDictionary {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableDictionary {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableDictionary {
    /// The value as a `Foundation.NSDictionary`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_dictionary(&self) -> NsDictionary {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableDictionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableDictionary> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableDictionary) -> bool {
        let _ = other;
        match self.absent {}
    }
}
