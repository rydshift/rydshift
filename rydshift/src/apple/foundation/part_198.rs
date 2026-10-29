// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPositionalSpecifier {
    /// `Foundation.NSPositionalSpecifier.objectSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "objectSpecifier", available = "macOS 15.0")
    )]
    pub fn object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// `Foundation.NSPositionalSpecifier.setInsertionClassDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setInsertionClassDescription(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_insertion_class_description(&self, class_description: &NsScriptClassDescription) {
        let _ = class_description;
        match self.absent {}
    }

    /// `Foundation.NSPositionalSpecifier.evaluate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "evaluate()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn evaluate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSPositionalSpecifier.insertionKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "insertionKey",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insertion_key(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSPositionalSpecifier.insertionIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "insertionIndex",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insertion_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSPositionalSpecifier.insertionReplaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "insertionReplaces",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insertion_replaces(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSPositionalSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsPositionalSpecifier {
        platform.never()
    }
}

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
