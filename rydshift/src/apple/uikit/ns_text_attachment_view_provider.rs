// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSTextAttachmentViewProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSTextAttachmentViewProvider")
)]
pub struct NsTextAttachmentViewProvider {
    pub(crate) absent: Absent,
}

impl Clone for NsTextAttachmentViewProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextAttachmentViewProvider {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextAttachmentViewProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachmentViewProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachmentViewProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextAttachmentViewProvider {
    /// `UIKit.NSTextAttachmentViewProvider.textAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAttachment"))]
    pub fn text_attachment(&self) -> Option<NsTextAttachment> {
        match self.absent {}
    }

    /// `UIKit.NSTextAttachmentViewProvider.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextAttachmentViewProvider.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachmentViewProvider.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachmentViewProvider.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `UIKit.NSTextAttachmentViewProvider.tracksTextAttachmentViewBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tracksTextAttachmentViewBounds")
    )]
    pub fn tracks_text_attachment_view_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachmentViewProvider.tracksTextAttachmentViewBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tracksTextAttachmentViewBounds", set)
    )]
    pub fn set_tracks_text_attachment_view_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.NSTextContainer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextContainer"))]
pub struct NsTextContainer {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContainer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextContainer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextContainer {
    /// `UIKit.NSTextContainer.init(size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:)"))]
    pub fn with_size(platform: Platform, size: CgSize) -> NsTextContainer {
        let _ = size;
        platform.never()
    }

    /// `UIKit.NSTextContainer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsTextContainer {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextContainer.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContainer.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size", set))]
    pub fn set_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContainer.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding"))]
    pub fn line_fragment_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContainer.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding", set))]
    pub fn set_line_fragment_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.maximumNumberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfLines"))]
    pub fn maximum_number_of_lines(&self) -> isize {
        match self.absent {}
    }
}
