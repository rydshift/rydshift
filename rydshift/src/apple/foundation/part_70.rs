// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FormatStyleCapitalizationContext {
    /// `Foundation.FormatStyleCapitalizationContext.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.standalone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standalone"))]
    pub fn standalone(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.listItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "listItem"))]
    pub fn list_item(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.beginningOfSentence`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "beginningOfSentence")
    )]
    pub fn beginning_of_sentence(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.middleOfSentence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "middleOfSentence"))]
    pub fn middle_of_sentence(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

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
