// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDictionary {
    /// `Foundation.NSDictionary.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDictionary> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDictionary.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.descriptionInStringsFileFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "descriptionInStringsFileFormat")
    )]
    pub fn description_in_strings_file_format(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description_with_locale(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSDictionary.description(withLocale:indent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "description(withLocale:indent:)")
    )]
    pub fn description_with_locale_indent(
        &self,
        locale: Option<&NsObject>,
        level: isize,
    ) -> String {
        let _ = (locale, level);
        match self.absent {}
    }

    /// `Foundation.NSDictionary.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)", throws))]
    pub fn write(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.NSDictionary.init(object:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:forKey:)"))]
    pub fn with_object_for_key(
        platform: Platform,
        object: &NsObject,
        key: &AnyNsCopying,
    ) -> NsDictionary {
        let _ = (object, key);
        platform.never()
    }

    /// `Foundation.NSDictionary.init(objects:forKeys:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(objects:forKeys:)"))]
    pub fn with_objects_for_keys(
        platform: Platform,
        objects: &[&NsObject],
        keys: &[&AnyNsCopying],
    ) -> NsDictionary {
        let _ = (objects, keys);
        platform.never()
    }

    /// `Foundation.NSDictionary.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsDictionary {
    /// `Foundation.NSDictionary.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSDictionary.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDictionary.Iterator")
)]
pub struct NsDictionaryIterator {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryIterator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryIterator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any Foundation.NSDiscardableContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSDiscardableContent")
)]
pub struct AnyNsDiscardableContent {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDiscardableContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDiscardableContent {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDiscardableContent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSDistributedLock`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSDistributedLock",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsDistributedLock {
    pub(crate) absent: Absent,
}

impl Clone for NsDistributedLock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDistributedLock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDistributedLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDistributedLock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDistributedLock) -> bool {
        let _ = other;
        match self.absent {}
    }
}
