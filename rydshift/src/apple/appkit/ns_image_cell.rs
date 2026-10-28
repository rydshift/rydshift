// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSImageCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSImageCell", main_actor)
)]
pub struct NsImageCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsImageCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsImageCell {
    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSImageCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImageCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImageCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

/// `AppKit.NSImage.DynamicRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImage.DynamicRange"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageDynamicRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "constrainedHigh"))]
    ConstrainedHigh,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "high"))]
    High,
}

/// `AppKit.NSImageInterpolation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImageInterpolation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageInterpolation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "high"))]
    High,
}

/// `AppKit.NSImage.LayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSImage.LayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageLayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `AppKit.NSImage.LoadStatus`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImage.LoadStatus"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageLoadStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "completed"))]
    Completed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "invalidData"))]
    InvalidData,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unexpectedEOF"))]
    UnexpectedEof,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "readError"))]
    ReadError,
}

/// `AppKit.NSImageRep`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSImageRep"))]
pub struct NsImageRep {
    pub(crate) absent: Absent,
}

impl Clone for NsImageRep {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsImageRep {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSImageRep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImageRep> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImageRep) -> bool {
        let _ = other;
        match self.absent {}
    }
}
