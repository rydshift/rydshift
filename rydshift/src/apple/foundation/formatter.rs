// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Formatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Formatter"))]
pub struct Formatter {
    pub(crate) absent: Absent,
}

impl Clone for Formatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Formatter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Formatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Formatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Formatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Formatter {
    /// `Foundation.Formatter.string(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(for:)"))]
    pub fn string(&self, obj: Option<&NsObject>) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.Formatter.editingString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "editingString(for:)"))]
    pub fn editing_string(&self, obj: &NsObject) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.Formatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Formatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.Formatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Formatter {
        platform.never()
    }

    /// `Foundation.Formatter.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `Foundation.Formatter.Context`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.Formatter.Context"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FormatterContext(pub isize);

impl FormatterContext {
    /// `Foundation.Formatter.Context.unknown`.
    pub const UNKNOWN: FormatterContext = FormatterContext(0);

    /// `Foundation.Formatter.Context.dynamic`.
    pub const DYNAMIC: FormatterContext = FormatterContext(1);

    /// `Foundation.Formatter.Context.standalone`.
    pub const STANDALONE: FormatterContext = FormatterContext(2);

    /// `Foundation.Formatter.Context.listItem`.
    pub const LIST_ITEM: FormatterContext = FormatterContext(3);

    /// `Foundation.Formatter.Context.beginningOfSentence`.
    pub const BEGINNING_OF_SENTENCE: FormatterContext = FormatterContext(4);

    /// `Foundation.Formatter.Context.middleOfSentence`.
    pub const MIDDLE_OF_SENTENCE: FormatterContext = FormatterContext(5);
}

/// `Foundation.Formatter.UnitStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.Formatter.UnitStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FormatterUnitStyle(pub isize);

impl FormatterUnitStyle {
    /// `Foundation.Formatter.UnitStyle.short`.
    pub const SHORT: FormatterUnitStyle = FormatterUnitStyle(1);

    /// `Foundation.Formatter.UnitStyle.medium`.
    pub const MEDIUM: FormatterUnitStyle = FormatterUnitStyle(2);

    /// `Foundation.Formatter.UnitStyle.long`.
    pub const LONG: FormatterUnitStyle = FormatterUnitStyle(3);
}

/// `Foundation.HTTPCookie`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.HTTPCookie"))]
pub struct HttpCookie {
    pub(crate) absent: Absent,
}

impl Clone for HttpCookie {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HttpCookie {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.HTTPCookie`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<HttpCookie> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &HttpCookie) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl HttpCookie {
    /// `Foundation.HTTPCookie.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.expiresDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expiresDate"))]
    pub fn expires_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.isSessionOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSessionOnly"))]
    pub fn is_session_only(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.domain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domain"))]
    pub fn domain(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.isSecure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecure"))]
    pub fn is_secure(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.isHTTPOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHTTPOnly"))]
    pub fn is_http_only(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.comment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "comment"))]
    pub fn comment(&self) -> Option<String> {
        match self.absent {}
    }
}
