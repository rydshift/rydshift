// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMetadataQuery {
    /// `Foundation.NSMetadataQuery.operationQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "operationQueue"))]
    pub fn operation_queue(&self) -> Option<OperationQueue> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.operationQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "operationQueue", set))]
    pub fn set_operation_queue(&self, value: Option<&OperationQueue>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.start()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "start()"))]
    pub fn start(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.stop()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stop()"))]
    pub fn stop(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.isStarted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isStarted"))]
    pub fn is_started(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.isGathering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isGathering"))]
    pub fn is_gathering(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.isStopped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isStopped"))]
    pub fn is_stopped(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.disableUpdates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableUpdates()"))]
    pub fn disable_updates(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.enableUpdates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableUpdates()"))]
    pub fn enable_updates(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.resultCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resultCount"))]
    pub fn result_count(&self) -> isize {
        match self.absent {}
    }
}

impl NsMetadataQuery {
    /// `Foundation.NSMetadataQuery.index(ofResult:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(ofResult:)"))]
    pub fn index_(&self, result: &NsObject) -> isize {
        let _ = result;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.groupedResults`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupedResults"))]
    pub fn grouped_results(&self) -> Vec<NsMetadataQueryResultGroup> {
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMetadataQuery {
        platform.never()
    }
}

/// `Foundation.NSMetadataQueryAttributeValueTuple`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMetadataQueryAttributeValueTuple")
)]
pub struct NsMetadataQueryAttributeValueTuple {
    pub(crate) absent: Absent,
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
    pub(crate) absent: Absent,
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
