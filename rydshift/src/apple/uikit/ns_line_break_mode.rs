// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSLineBreakMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.NSLineBreakMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLineBreakMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byWordWrapping"))]
    ByWordWrapping,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byCharWrapping"))]
    ByCharWrapping,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byClipping"))]
    ByClipping,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byTruncatingHead"))]
    ByTruncatingHead,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byTruncatingTail"))]
    ByTruncatingTail,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byTruncatingMiddle"))]
    ByTruncatingMiddle,
}

/// `UIKit.NSMutableParagraphStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSMutableParagraphStyle")
)]
pub struct NsMutableParagraphStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableParagraphStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// The value as a `UIKit.NSParagraphStyle`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_paragraph_style(&self) -> NsParagraphStyle {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSMutableParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableParagraphStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableParagraphStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.lineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineSpacing"))]
    pub fn line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineSpacing", set))]
    pub fn set_line_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.paragraphSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacing"))]
    pub fn paragraph_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.paragraphSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacing", set))]
    pub fn set_paragraph_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.firstLineHeadIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstLineHeadIndent"))]
    pub fn first_line_head_indent(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.firstLineHeadIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstLineHeadIndent", set))]
    pub fn set_first_line_head_indent(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.headIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headIndent"))]
    pub fn head_indent(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.headIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headIndent", set))]
    pub fn set_head_indent(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.tailIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tailIndent"))]
    pub fn tail_indent(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.tailIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tailIndent", set))]
    pub fn set_tail_indent(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.minimumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineHeight"))]
    pub fn minimum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.minimumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineHeight", set))]
    pub fn set_minimum_line_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.maximumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumLineHeight"))]
    pub fn maximum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.maximumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumLineHeight", set))]
    pub fn set_maximum_line_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection", set))]
    pub fn set_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.lineHeightMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeightMultiple"))]
    pub fn line_height_multiple(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineHeightMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeightMultiple", set))]
    pub fn set_line_height_multiple(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
