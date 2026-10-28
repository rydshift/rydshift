// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.Progress.isOld`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isOld", available = "macOS 15.0")
    )]
    pub fn is_old(&self) -> bool {
        match self.absent {}
    }
}

impl Progress {
    /// `Foundation.Progress.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Progress {
        platform.never()
    }
}

/// `Foundation.PropertyListDecoder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.PropertyListDecoder")
)]
pub struct PropertyListDecoder {
    absent: Absent,
}

impl Clone for PropertyListDecoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PropertyListDecoder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &PropertyListDecoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl PropertyListDecoder {
    /// `Foundation.PropertyListDecoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PropertyListDecoder {
        platform.never()
    }
}

/// `Foundation.PropertyListEncoder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.PropertyListEncoder")
)]
pub struct PropertyListEncoder {
    absent: Absent,
}

impl Clone for PropertyListEncoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PropertyListEncoder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &PropertyListEncoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}
