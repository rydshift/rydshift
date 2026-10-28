// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableCharacterSet {
    /// `Foundation.NSMutableCharacterSet.symbol()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "symbol()"))]
    pub fn symbol(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.newline()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "newline()"))]
    pub fn newline(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, a_range: NsRange) -> NsMutableCharacterSet {
        let _ = a_range;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(charactersIn:)"))]
    pub fn with_characters_in(platform: Platform, a_string: &str) -> NsMutableCharacterSet {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(bitmapRepresentation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bitmapRepresentation:)"))]
    pub fn with_bitmap_representation(platform: Platform, data: &[u8]) -> NsMutableCharacterSet {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(
        platform: Platform,
        f_name: &str,
    ) -> Option<NsMutableCharacterSet> {
        let _ = f_name;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsMutableCharacterSet {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }
}

/// `any Foundation.NSMutableCopying`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSMutableCopying")
)]
pub struct AnyNsMutableCopying {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsMutableCopying {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsMutableCopying {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsMutableCopying) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSMutableData`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableData"))]
pub struct NsMutableData {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableData {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableData {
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

    /// The value, where `object` is a `Foundation.NSMutableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableData> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableData) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
