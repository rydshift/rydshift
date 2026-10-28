// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMetadataQueryAttributeValueTuple`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMetadataQueryAttributeValueTuple")
)]
pub struct NsMetadataQueryAttributeValueTuple {
    absent: Absent,
}

impl Clone for NsMetadataQueryAttributeValueTuple {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMetadataQueryAttributeValueTuple {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMetadataQueryAttributeValueTuple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMetadataQueryAttributeValueTuple> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMetadataQueryAttributeValueTuple) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMetadataQueryAttributeValueTuple {
    /// `Foundation.NSMetadataQueryAttributeValueTuple.attribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribute"))]
    pub fn attribute(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQueryAttributeValueTuple.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQueryAttributeValueTuple.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMetadataQueryAttributeValueTuple {
        platform.never()
    }
}

/// `Foundation.NSMetadataQueryResultGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMetadataQueryResultGroup")
)]
pub struct NsMetadataQueryResultGroup {
    absent: Absent,
}

impl Clone for NsMetadataQueryResultGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMetadataQueryResultGroup {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMetadataQueryResultGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMetadataQueryResultGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMetadataQueryResultGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMetadataQueryResultGroup {
    /// `Foundation.NSMetadataQueryResultGroup.attribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribute"))]
    pub fn attribute(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQueryResultGroup.subgroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subgroups"))]
    pub fn subgroups(&self) -> Option<Vec<NsMetadataQueryResultGroup>> {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQueryResultGroup.resultCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resultCount"))]
    pub fn result_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQueryResultGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMetadataQueryResultGroup {
        platform.never()
    }
}

/// `Foundation.NSMiddleSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSMiddleSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsMiddleSpecifier {
    absent: Absent,
}

impl Clone for NsMiddleSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMiddleSpecifier {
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

    /// The value, where `object` is a `Foundation.NSMiddleSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMiddleSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMiddleSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
