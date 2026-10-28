// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ProgressKind {
    /// `Foundation.ProgressKind.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> ProgressKind {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.ProgressKind.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> ProgressKind {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.ProgressKind.file`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "file"))]
    pub fn file(platform: Platform) -> ProgressKind {
        platform.never()
    }
}

/// `any Foundation.ProgressReporting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.ProgressReporting")
)]
pub struct AnyProgressReporting {
    pub(crate) absent: Absent,
}

impl Clone for AnyProgressReporting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyProgressReporting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyProgressReporting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.ProgressUserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.ProgressUserInfoKey")
)]
pub struct ProgressUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for ProgressUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProgressUserInfoKey {
    /// `Foundation.ProgressUserInfoKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> ProgressUserInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> ProgressUserInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.estimatedTimeRemainingKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "estimatedTimeRemainingKey")
    )]
    pub fn estimated_time_remaining_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.throughputKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "throughputKey"))]
    pub fn throughput_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.fileOperationKindKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileOperationKindKey")
    )]
    pub fn file_operation_kind_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.fileURLKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileURLKey"))]
    pub fn file_url_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.fileTotalCountKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileTotalCountKey"))]
    pub fn file_total_count_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.fileCompletedCountKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileCompletedCountKey")
    )]
    pub fn file_completed_count_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.fileAnimationImageKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileAnimationImageKey", available = "macOS 15.0")
    )]
    pub fn file_animation_image_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }

    /// `Foundation.ProgressUserInfoKey.fileAnimationImageOriginalRectKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "fileAnimationImageOriginalRectKey",
            available = "macOS 15.0"
        )
    )]
    pub fn file_animation_image_original_rect_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }
}

impl ProgressUserInfoKey {
    /// `Foundation.ProgressUserInfoKey.fileIconKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileIconKey", available = "macOS 15.0")
    )]
    pub fn file_icon_key(platform: Platform) -> ProgressUserInfoKey {
        platform.never()
    }
}

/// `Foundation.PropertyListDecoder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.PropertyListDecoder")
)]
pub struct PropertyListDecoder {
    pub(crate) absent: Absent,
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
    pub(crate) absent: Absent,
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

impl PropertyListEncoder {
    /// `Foundation.PropertyListEncoder.outputFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormat"))]
    pub fn output_format(&self) -> PropertyListSerializationPropertyListFormat {
        match self.absent {}
    }

    /// Sets `Foundation.PropertyListEncoder.outputFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormat", set))]
    pub fn set_output_format(&self, value: PropertyListSerializationPropertyListFormat) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PropertyListEncoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PropertyListEncoder {
        platform.never()
    }
}
