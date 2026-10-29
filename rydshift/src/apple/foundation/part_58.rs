// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDictionary {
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

    /// `Foundation.NSDictionary.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSEdgeInsets`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSEdgeInsets"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NsEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "top"))]
    pub top: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "left"))]
    pub left: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bottom"))]
    pub bottom: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "right"))]
    pub right: f64,
}

impl NsEdgeInsets {
    /// `Foundation.NSEdgeInsets.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsEdgeInsets {
        platform.never()
    }

    /// `Foundation.NSEdgeInsets.init(top:left:bottom:right:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(top:left:bottom:right:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_top_left_bottom_right(
        platform: Platform,
        top: f64,
        left: f64,
        bottom: f64,
        right: f64,
    ) -> NsEdgeInsets {
        let _ = (top, left, bottom, right);
        platform.never()
    }
}

/// `Foundation.NSException`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSException"))]
pub struct NsException {
    pub(crate) absent: Absent,
}

impl Clone for NsException {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsException {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsException> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsException) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsException {
    /// `Foundation.NSException.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsExceptionName {
        match self.absent {}
    }

    /// `Foundation.NSException.reason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reason"))]
    pub fn reason(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSException.callStackReturnAddresses`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "callStackReturnAddresses"))]
    pub fn call_stack_return_addresses(&self) -> Vec<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSException.callStackSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "callStackSymbols"))]
    pub fn call_stack_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSException.raise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "raise()"))]
    pub fn raise(&self) {
        match self.absent {}
    }

    /// `Foundation.NSException.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsException> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSException.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsException {
        platform.never()
    }

    /// `Foundation.NSException.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSException.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSExceptionName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSExceptionName")
)]
pub struct NsExceptionName {
    pub(crate) absent: Absent,
}

impl Clone for NsExceptionName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
