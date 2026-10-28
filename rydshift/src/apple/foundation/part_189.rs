// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `Foundation.NSPropertySpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSPropertySpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsPropertySpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsPropertySpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPropertySpecifier {
    /// The value as a `Foundation.NSScriptObjectSpecifier`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPropertySpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPropertySpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPropertySpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPropertySpecifier {
    /// `Foundation.NSPropertySpecifier.init(containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_specifier_key(
        platform: Platform,
        container: &NsScriptObjectSpecifier,
        property: &str,
    ) -> NsPropertySpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSPropertySpecifier.init(containerClassDescription:containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
    ) -> NsPropertySpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSPropertySpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsPropertySpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSPropertySpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsPropertySpecifier {
        platform.never()
    }
}

/// `Foundation.NSProtocolChecker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSProtocolChecker",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsProtocolChecker {
    pub(crate) absent: Absent,
}

impl Clone for NsProtocolChecker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsProtocolChecker {
    /// The value as a `Foundation.NSProxy`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_proxy(&self) -> NsProxy {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSProtocolChecker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsProxy) -> Option<NsProtocolChecker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsProtocolChecker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsProtocolChecker {
    /// `Foundation.NSProtocolChecker.target`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "target", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn target(&self) -> Option<NsObject> {
        match self.absent {}
    }
}
