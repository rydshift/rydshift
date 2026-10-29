// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl OperationQueue {
    /// Sets `Foundation.OperationQueue.isSuspended`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSuspended", set))]
    pub fn set_is_suspended(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.OperationQueue.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.qualityOfService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "qualityOfService"))]
    pub fn quality_of_service(&self) -> QualityOfService {
        match self.absent {}
    }

    /// Sets `Foundation.OperationQueue.qualityOfService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "qualityOfService", set))]
    pub fn set_quality_of_service(&self, value: QualityOfService) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.cancelAllOperations()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelAllOperations()"))]
    pub fn cancel_all_operations(&self) {
        match self.absent {}
    }

    /// `Foundation.OperationQueue.waitUntilAllOperationsAreFinished()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "waitUntilAllOperationsAreFinished()")
    )]
    pub fn wait_until_all_operations_are_finished(&self) {
        match self.absent {}
    }

    /// `Foundation.OperationQueue.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Option<OperationQueue> {
        platform.never()
    }

    /// `Foundation.OperationQueue.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(platform: Platform) -> OperationQueue {
        platform.never()
    }

    /// `Foundation.OperationQueue.defaultMaxConcurrentOperationCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultMaxConcurrentOperationCount")
    )]
    pub fn default_max_concurrent_operation_count(platform: Platform) -> isize {
        platform.never()
    }
}

impl OperationQueue {
    /// `Foundation.OperationQueue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> OperationQueue {
        platform.never()
    }
}

/// `Foundation.Operation.QueuePriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.Operation.QueuePriority")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OperationQueuePriority(pub isize);

impl OperationQueuePriority {
    /// `Foundation.Operation.QueuePriority.veryLow`.
    pub const VERY_LOW: OperationQueuePriority = OperationQueuePriority(-8);

    /// `Foundation.Operation.QueuePriority.low`.
    pub const LOW: OperationQueuePriority = OperationQueuePriority(-4);

    /// `Foundation.Operation.QueuePriority.normal`.
    pub const NORMAL: OperationQueuePriority = OperationQueuePriority(0);

    /// `Foundation.Operation.QueuePriority.high`.
    pub const HIGH: OperationQueuePriority = OperationQueuePriority(4);

    /// `Foundation.Operation.QueuePriority.veryHigh`.
    pub const VERY_HIGH: OperationQueuePriority = OperationQueuePriority(8);
}

/// `Foundation.OperationQueue.SchedulerOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.OperationQueue.SchedulerOptions")
)]
pub struct OperationQueueSchedulerOptions {
    pub(crate) absent: Absent,
}

impl Clone for OperationQueueSchedulerOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.OperationQueue.SchedulerTimeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.OperationQueue.SchedulerTimeType")
)]
pub struct OperationQueueSchedulerTimeType {
    pub(crate) absent: Absent,
}

impl Clone for OperationQueueSchedulerTimeType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
