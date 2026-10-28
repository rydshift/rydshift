// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextAttachmentCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextAttachmentCell", main_actor)
)]
pub struct NsTextAttachmentCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextAttachmentCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextAttachmentCell {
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

    /// The value, where `object` is a `AppKit.NSTextAttachmentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachmentCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachmentCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextAttachmentCell {
    /// `AppKit.NSTextAttachmentCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextAttachmentCell {
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTextAttachmentCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsTextAttachmentCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTextAttachmentCell {
        let _ = coder;
        main.never()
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
