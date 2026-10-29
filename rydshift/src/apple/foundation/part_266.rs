// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Progress {
    /// `Foundation.Progress.estimatedTimeRemaining`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedTimeRemaining"))]
    pub fn estimated_time_remaining(&self) -> Option<f64> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.estimatedTimeRemaining`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedTimeRemaining", set)
    )]
    pub fn set_estimated_time_remaining(&self, value: Option<f64>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.throughput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "throughput"))]
    pub fn throughput(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.throughput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "throughput", set))]
    pub fn set_throughput(&self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.fileTotalCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileTotalCount"))]
    pub fn file_total_count(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.fileTotalCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileTotalCount", set))]
    pub fn set_file_total_count(&self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.fileCompletedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileCompletedCount"))]
    pub fn file_completed_count(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.fileCompletedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileCompletedCount", set))]
    pub fn set_file_completed_count(&self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.current()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "current()"))]
    pub fn current(platform: Platform) -> Option<Progress> {
        platform.never()
    }

    /// `Foundation.Progress.init(totalUnitCount:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(totalUnitCount:)"))]
    pub fn with_total_unit_count(platform: Platform, unit_count: i64) -> Progress {
        let _ = unit_count;
        platform.never()
    }
}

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

    /// `Foundation.Progress.setUserInfoObject(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setUserInfoObject(_:forKey:)")
    )]
    pub fn set_user_info_object(
        &self,
        object_or_nil: Option<&NsObject>,
        key: &ProgressUserInfoKey,
    ) {
        let _ = (object_or_nil, key);
        match self.absent {}
    }
}
