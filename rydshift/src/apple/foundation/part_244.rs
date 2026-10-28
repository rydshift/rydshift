// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Operation {
    /// `Foundation.Operation.removeDependency(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeDependency(_:)"))]
    pub fn remove_dependency(&self, op: &Operation) {
        let _ = op;
        match self.absent {}
    }

    /// `Foundation.Operation.dependencies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dependencies"))]
    pub fn dependencies(&self) -> Vec<Operation> {
        match self.absent {}
    }

    /// `Foundation.Operation.queuePriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queuePriority"))]
    pub fn queue_priority(&self) -> OperationQueuePriority {
        match self.absent {}
    }

    /// Sets `Foundation.Operation.queuePriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queuePriority", set))]
    pub fn set_queue_priority(&self, value: OperationQueuePriority) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Operation.waitUntilFinished()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "waitUntilFinished()"))]
    pub fn wait_until_finished(&self) {
        match self.absent {}
    }

    /// `Foundation.Operation.qualityOfService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "qualityOfService"))]
    pub fn quality_of_service(&self) -> QualityOfService {
        match self.absent {}
    }

    /// Sets `Foundation.Operation.qualityOfService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "qualityOfService", set))]
    pub fn set_quality_of_service(&self, value: QualityOfService) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Operation.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.Operation.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Operation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Operation {
        platform.never()
    }
}

/// `Foundation.OperationQueue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.OperationQueue"))]
pub struct OperationQueue {
    pub(crate) absent: Absent,
}

impl Clone for OperationQueue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OperationQueue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.OperationQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<OperationQueue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &OperationQueue) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl OperationQueue {
    /// `Foundation.OperationQueue.now`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "now"))]
    pub fn now(&self) -> OperationQueueSchedulerTimeType {
        match self.absent {}
    }

    /// `Foundation.OperationQueue.minimumTolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumTolerance"))]
    pub fn minimum_tolerance(&self) -> OperationQueueSchedulerTimeTypeStride {
        match self.absent {}
    }

    /// `Foundation.OperationQueue.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> Progress {
        match self.absent {}
    }

    /// `Foundation.OperationQueue.addOperation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addOperation(_:)"))]
    pub fn add_operation_operation(&self, op: &Operation) {
        let _ = op;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.addOperations(_:waitUntilFinished:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addOperations(_:waitUntilFinished:)")
    )]
    pub fn add_operations(&self, ops: &[&Operation], wait: bool) {
        let _ = (ops, wait);
        match self.absent {}
    }

    /// `Foundation.OperationQueue.addOperation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addOperation(_:)", callback = "hopped")
    )]
    pub fn add_operation_box_dyn_fn_mut(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.addBarrierBlock(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addBarrierBlock(_:)", callback = "hopped")
    )]
    pub fn add_barrier_block(&self, barrier: Box<dyn FnMut()>) {
        let _ = barrier;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.maxConcurrentOperationCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maxConcurrentOperationCount")
    )]
    pub fn max_concurrent_operation_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.OperationQueue.maxConcurrentOperationCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maxConcurrentOperationCount", set)
    )]
    pub fn set_max_concurrent_operation_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.isSuspended`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSuspended"))]
    pub fn is_suspended(&self) -> bool {
        match self.absent {}
    }
}
