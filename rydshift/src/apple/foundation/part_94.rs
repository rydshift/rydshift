// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Progress {
    /// `Foundation.Progress.discreteProgress(totalUnitCount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "discreteProgress(totalUnitCount:)")
    )]
    pub fn discrete_progress(platform: Platform, unit_count: i64) -> Progress {
        let _ = unit_count;
        platform.never()
    }

    /// `Foundation.Progress.init(totalUnitCount:parent:pendingUnitCount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(totalUnitCount:parent:pendingUnitCount:)")
    )]
    pub fn with_total_unit_count_parent_pending_unit_count(
        platform: Platform,
        unit_count: i64,
        parent: &Progress,
        portion_of_parent_total_unit_count: i64,
    ) -> Progress {
        let _ = (unit_count, parent, portion_of_parent_total_unit_count);
        platform.never()
    }

    /// `Foundation.Progress.becomeCurrent(withPendingUnitCount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "becomeCurrent(withPendingUnitCount:)")
    )]
    pub fn become_current(&self, unit_count: i64) {
        let _ = unit_count;
        match self.absent {}
    }

    /// `Foundation.Progress.resignCurrent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignCurrent()"))]
    pub fn resign_current(&self) {
        match self.absent {}
    }

    /// `Foundation.Progress.addChild(_:withPendingUnitCount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addChild(_:withPendingUnitCount:)")
    )]
    pub fn add_child(&self, child: &Progress, in_unit_count: i64) {
        let _ = (child, in_unit_count);
        match self.absent {}
    }

    /// `Foundation.Progress.totalUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalUnitCount"))]
    pub fn total_unit_count(&self) -> i64 {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.totalUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalUnitCount", set))]
    pub fn set_total_unit_count(&self, value: i64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.completedUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completedUnitCount"))]
    pub fn completed_unit_count(&self) -> i64 {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.completedUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completedUnitCount", set))]
    pub fn set_completed_unit_count(&self, value: i64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.localizedDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription"))]
    pub fn localized_description(&self) -> Option<String> {
        match self.absent {}
    }
}

impl Progress {
    /// Sets `Foundation.Progress.localizedDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription", set))]
    pub fn set_localized_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.localizedAdditionalDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedAdditionalDescription")
    )]
    pub fn localized_additional_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.localizedAdditionalDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedAdditionalDescription", set)
    )]
    pub fn set_localized_additional_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.isCancellable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCancellable"))]
    pub fn is_cancellable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.isCancellable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCancellable", set))]
    pub fn set_is_cancellable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.isPausable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPausable"))]
    pub fn is_pausable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.isPausable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPausable", set))]
    pub fn set_is_pausable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.isCancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCancelled"))]
    pub fn is_cancelled(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Progress.isPaused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPaused"))]
    pub fn is_paused(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Progress.isIndeterminate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIndeterminate"))]
    pub fn is_indeterminate(&self) -> bool {
        match self.absent {}
    }
}

impl Progress {
    /// `Foundation.Progress.fractionCompleted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fractionCompleted"))]
    pub fn fraction_completed(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.Progress.isFinished`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinished"))]
    pub fn is_finished(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Progress.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.Progress.pause()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pause()"))]
    pub fn pause(&self) {
        match self.absent {}
    }

    /// `Foundation.Progress.resume()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resume()"))]
    pub fn resume(&self) {
        match self.absent {}
    }

    /// `Foundation.Progress.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL"))]
    pub fn file_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL", set))]
    pub fn set_file_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.publish()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "publish()", available = "macOS 15.0")
    )]
    pub fn publish(&self) {
        match self.absent {}
    }

    /// `Foundation.Progress.unpublish()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unpublish()", available = "macOS 15.0")
    )]
    pub fn unpublish(&self) {
        match self.absent {}
    }

    /// `Foundation.Progress.removeSubscriber(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "removeSubscriber(_:)", available = "macOS 15.0")
    )]
    pub fn remove_subscriber(platform: Platform, subscriber: &NsObject) {
        let _ = subscriber;
        platform.never()
    }
}
