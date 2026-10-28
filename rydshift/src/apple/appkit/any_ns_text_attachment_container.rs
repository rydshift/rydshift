// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTextAttachmentContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextAttachmentContainer")
)]
pub struct AnyNsTextAttachmentContainer {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextAttachmentContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextAttachmentContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextAttachmentContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSTextAttachmentLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextAttachmentLayout")
)]
pub struct AnyNsTextAttachmentLayout {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextAttachmentLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextAttachmentLayout {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextAttachmentLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTextAttachmentViewProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextAttachmentViewProvider")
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

    /// The value, where `object` is a `AppKit.NSTextAttachmentViewProvider`.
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
    /// `AppKit.NSTextAttachmentViewProvider.init(textAttachment:parentView:textLayoutManager:location:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(textAttachment:parentView:textLayoutManager:location:)")
    )]
    pub fn with_text_attachment_parent_view_text_layout_manager_location(
        platform: Platform,
        text_attachment: &NsTextAttachment,
        parent_view: Option<&NsView>,
        text_layout_manager: Option<&NsTextLayoutManager>,
        location: &AnyNsTextLocation,
    ) -> NsTextAttachmentViewProvider {
        let _ = (text_attachment, parent_view, text_layout_manager, location);
        platform.never()
    }

    /// `AppKit.NSTextAttachmentViewProvider.textAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAttachment"))]
    pub fn text_attachment(&self) -> Option<NsTextAttachment> {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> AnyNsTextLocation {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachmentViewProvider.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.tracksTextAttachmentViewBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tracksTextAttachmentViewBounds")
    )]
    pub fn tracks_text_attachment_view_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachmentViewProvider.tracksTextAttachmentViewBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tracksTextAttachmentViewBounds", set)
    )]
    pub fn set_tracks_text_attachment_view_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSTextBlock`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextBlock"))]
pub struct NsTextBlock {
    pub(crate) absent: Absent,
}

impl Clone for NsTextBlock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextBlock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextBlock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextBlock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextBlock) -> bool {
        let _ = other;
        match self.absent {}
    }
}
