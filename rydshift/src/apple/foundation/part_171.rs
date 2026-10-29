// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMetadataQuery {
    /// `Foundation.NSMetadataQuery.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsMetadataQueryDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsMetadataQueryDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate"))]
    pub fn predicate(&self) -> Option<NsPredicate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate", set))]
    pub fn set_predicate(&self, value: Option<&NsPredicate>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors"))]
    pub fn sort_descriptors(&self) -> Vec<NsSortDescriptor> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors", set))]
    pub fn set_sort_descriptors(&self, value: &[&NsSortDescriptor]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.valueListAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueListAttributes"))]
    pub fn value_list_attributes(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.valueListAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueListAttributes", set))]
    pub fn set_value_list_attributes(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.groupingAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingAttributes"))]
    pub fn grouping_attributes(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.groupingAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingAttributes", set))]
    pub fn set_grouping_attributes(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMetadataQuery {
    /// `Foundation.NSMetadataQuery.notificationBatchingInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "notificationBatchingInterval")
    )]
    pub fn notification_batching_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.notificationBatchingInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "notificationBatchingInterval", set)
    )]
    pub fn set_notification_batching_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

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
}

impl NsMetadataQuery {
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
