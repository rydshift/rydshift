// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSPredicate`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSPredicate"))]
pub struct NsPredicate {
    pub(crate) absent: Absent,
}

impl Clone for NsPredicate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPredicate {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPredicate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPredicate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPredicate {
    /// `Foundation.NSPredicate.init(format:argumentArray:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(format:argumentArray:)"))]
    pub fn with_format_argument_array(
        platform: Platform,
        predicate_format: &str,
        arguments: Option<&[&NsObject]>,
    ) -> NsPredicate {
        let _ = (predicate_format, arguments);
        platform.never()
    }

    /// `Foundation.NSPredicate.init(fromMetadataQueryString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fromMetadataQueryString:)", available = "macOS 15.0")
    )]
    pub fn with_from_metadata_query_string(
        platform: Platform,
        query_string: &str,
    ) -> Option<NsPredicate> {
        let _ = query_string;
        platform.never()
    }

    /// `Foundation.NSPredicate.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value(platform: Platform, value: bool) -> NsPredicate {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSPredicate.predicateFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicateFormat"))]
    pub fn predicate_format(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSPredicate.evaluate(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "evaluate(with:)"))]
    pub fn evaluate(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSPredicate.allowEvaluation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowEvaluation()"))]
    pub fn allow_evaluation(&self) {
        match self.absent {}
    }

    /// `Foundation.NSPredicate.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsPredicate> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSPredicate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPredicate {
        platform.never()
    }

    /// `Foundation.NSPredicate.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSPredicate.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSRange"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "location"))]
    pub location: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "length"))]
    pub length: isize,
}

/// `Foundation.NSScriptObjectSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptObjectSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptObjectSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptObjectSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptObjectSpecifier {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptObjectSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptObjectSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptObjectSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
