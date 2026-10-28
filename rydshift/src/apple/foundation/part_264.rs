// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Progress {
    /// `Foundation.Progress.isIndeterminate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIndeterminate"))]
    pub fn is_indeterminate(&self) -> bool {
        match self.absent {}
    }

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

    /// `Foundation.Progress.kind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "kind"))]
    pub fn kind(&self) -> Option<ProgressKind> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.kind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "kind", set))]
    pub fn set_kind(&self, value: Option<&ProgressKind>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.fileOperationKind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileOperationKind"))]
    pub fn file_operation_kind(&self) -> Option<ProgressFileOperationKind> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.fileOperationKind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileOperationKind", set))]
    pub fn set_file_operation_kind(&self, value: Option<&ProgressFileOperationKind>) {
        let _ = value;
        match self.absent {}
    }
}

impl Progress {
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

    /// `Foundation.Progress.isOld`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isOld", available = "macOS 15.0")
    )]
    pub fn is_old(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Progress.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Progress {
        platform.never()
    }
}

/// `Foundation.Progress.FileOperationKind`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Progress.FileOperationKind")
)]
pub struct ProgressFileOperationKind {
    pub(crate) absent: Absent,
}

impl Clone for ProgressFileOperationKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProgressFileOperationKind {
    /// `Foundation.Progress.FileOperationKind.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> ProgressFileOperationKind {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> ProgressFileOperationKind {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.downloading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downloading"))]
    pub fn downloading(platform: Platform) -> ProgressFileOperationKind {
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.decompressingAfterDownloading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "decompressingAfterDownloading")
    )]
    pub fn decompressing_after_downloading(platform: Platform) -> ProgressFileOperationKind {
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.receiving`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "receiving"))]
    pub fn receiving(platform: Platform) -> ProgressFileOperationKind {
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.copying`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copying"))]
    pub fn copying(platform: Platform) -> ProgressFileOperationKind {
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.uploading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uploading"))]
    pub fn uploading(platform: Platform) -> ProgressFileOperationKind {
        platform.never()
    }

    /// `Foundation.Progress.FileOperationKind.duplicating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "duplicating"))]
    pub fn duplicating(platform: Platform) -> ProgressFileOperationKind {
        platform.never()
    }
}

/// `Foundation.ProgressKind`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.ProgressKind"))]
pub struct ProgressKind {
    pub(crate) absent: Absent,
}

impl Clone for ProgressKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
