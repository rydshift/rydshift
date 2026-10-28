// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsMutableDictionary {
    /// `Foundation.NSMutableDictionary.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, a_key: &NsObject) {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.setObject(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setObject(_:forKey:)"))]
    pub fn set_object(&self, an_object: &NsObject, a_key: &AnyNsCopying) {
        let _ = (an_object, a_key);
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableDictionary {
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, num_items: isize) -> NsMutableDictionary {
        let _ = num_items;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableDictionary> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.removeAllObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllObjects()"))]
    pub fn remove_all_objects(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.removeObjects(forKeys:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(forKeys:)"))]
    pub fn remove_objects(&self, key_array: &[&NsObject]) {
        let _ = key_array;
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init(sharedKeySet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(sharedKeySet:)"))]
    pub fn with_shared_key_set(platform: Platform, keyset: &NsObject) -> NsMutableDictionary {
        let _ = keyset;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init(dictionary:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(dictionary:)"))]
    pub fn with_dictionary(
        platform: Platform,
        other_dictionary: &NsDictionary,
    ) -> NsMutableDictionary {
        let _ = other_dictionary;
        platform.never()
    }
}

impl NsMutableDictionary {
    /// `Foundation.NSMutableDictionary.init(object:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:forKey:)"))]
    pub fn with_object_for_key(
        platform: Platform,
        object: &NsObject,
        key: &AnyNsCopying,
    ) -> NsMutableDictionary {
        let _ = (object, key);
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(objects:forKeys:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(objects:forKeys:)"))]
    pub fn with_objects_for_keys(
        platform: Platform,
        objects: &[&NsObject],
        keys: &[&AnyNsCopying],
    ) -> NsMutableDictionary {
        let _ = (objects, keys);
        platform.never()
    }
}
