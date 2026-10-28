// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageCell {
    /// `AppKit.NSImageCell.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment"))]
    pub fn image_alignment(&self) -> NsImageAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageCell.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment", set))]
    pub fn set_image_alignment(&self, value: NsImageAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageCell.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageCell.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageCell.imageFrameStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageFrameStyle"))]
    pub fn image_frame_style(&self) -> NsImageViewFrameStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageCell.imageFrameStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageFrameStyle", set))]
    pub fn set_image_frame_style(&self, value: NsImageViewFrameStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsImageCell {
        main.never()
    }

    /// `AppKit.NSImageCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsImageCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSImageCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsImageCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSImageCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsImageCell {
        let _ = coder;
        main.never()
    }
}

/// `any AppKit.NSImageDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSImageDelegate"))]
pub struct AnyNsImageDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsImageDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsImageDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsImageDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsImageDelegate {
    /// An object that conforms to `AppKit.NSImageDelegate` by `value`'s impl of `NsImageDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsImageDelegate>(main: MainThread, value: T) -> AnyNsImageDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSImageDelegate`, which a type conforms to through an adapter: `AnyNsImageDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSImageDelegate"))]
pub trait NsImageDelegate: Sized + 'static {}

/// `AppKit.NSImage.DynamicRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImage.DynamicRange"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageDynamicRange(pub isize);

impl NsImageDynamicRange {
    /// `AppKit.NSImage.DynamicRange.unspecified`.
    pub const UNSPECIFIED: NsImageDynamicRange = NsImageDynamicRange(-1);

    /// `AppKit.NSImage.DynamicRange.standard`.
    pub const STANDARD: NsImageDynamicRange = NsImageDynamicRange(0);

    /// `AppKit.NSImage.DynamicRange.constrainedHigh`.
    pub const CONSTRAINED_HIGH: NsImageDynamicRange = NsImageDynamicRange(1);

    /// `AppKit.NSImage.DynamicRange.high`.
    pub const HIGH: NsImageDynamicRange = NsImageDynamicRange(2);
}

/// `AppKit.NSImageInterpolation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImageInterpolation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageInterpolation(pub usize);

impl NsImageInterpolation {
    /// `AppKit.NSImageInterpolation.default`.
    pub const DEFAULT: NsImageInterpolation = NsImageInterpolation(0);

    /// `AppKit.NSImageInterpolation.none`.
    pub const NONE: NsImageInterpolation = NsImageInterpolation(1);

    /// `AppKit.NSImageInterpolation.low`.
    pub const LOW: NsImageInterpolation = NsImageInterpolation(2);

    /// `AppKit.NSImageInterpolation.medium`.
    pub const MEDIUM: NsImageInterpolation = NsImageInterpolation(4);

    /// `AppKit.NSImageInterpolation.high`.
    pub const HIGH: NsImageInterpolation = NsImageInterpolation(3);
}

/// `AppKit.NSImage.LayoutDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImage.LayoutDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageLayoutDirection(pub isize);

impl NsImageLayoutDirection {
    /// `AppKit.NSImage.LayoutDirection.unspecified`.
    pub const UNSPECIFIED: NsImageLayoutDirection = NsImageLayoutDirection(-1);

    /// `AppKit.NSImage.LayoutDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsImageLayoutDirection = NsImageLayoutDirection(2);

    /// `AppKit.NSImage.LayoutDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsImageLayoutDirection = NsImageLayoutDirection(3);
}

/// `AppKit.NSImage.LoadStatus`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImage.LoadStatus"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageLoadStatus(pub usize);

impl NsImageLoadStatus {
    /// `AppKit.NSImage.LoadStatus.completed`.
    pub const COMPLETED: NsImageLoadStatus = NsImageLoadStatus(0);

    /// `AppKit.NSImage.LoadStatus.cancelled`.
    pub const CANCELLED: NsImageLoadStatus = NsImageLoadStatus(1);

    /// `AppKit.NSImage.LoadStatus.invalidData`.
    pub const INVALID_DATA: NsImageLoadStatus = NsImageLoadStatus(2);

    /// `AppKit.NSImage.LoadStatus.unexpectedEOF`.
    pub const UNEXPECTED_EOF: NsImageLoadStatus = NsImageLoadStatus(3);

    /// `AppKit.NSImage.LoadStatus.readError`.
    pub const READ_ERROR: NsImageLoadStatus = NsImageLoadStatus(4);
}
