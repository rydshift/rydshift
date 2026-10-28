// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableCellView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableCellView", main_actor)
)]
pub struct NsTableCellView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableCellView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableCellView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableCellView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableCellView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableCellView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableCellView {
    /// `AppKit.NSTableCellView.textField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textField"))]
    pub fn text_field(&self) -> Option<NsTextField> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableCellView.textField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textField", set))]
    pub fn set_text_field(&self, value: Option<&NsTextField>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableCellView.imageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageView"))]
    pub fn image_view(&self) -> Option<NsImageView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableCellView.imageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageView", set))]
    pub fn set_image_view(&self, value: Option<&NsImageView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableCellView.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle"))]
    pub fn background_style(&self) -> NsViewBackgroundStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableCellView.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle", set))]
    pub fn set_background_style(&self, value: NsViewBackgroundStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableCellView.rowSizeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSizeStyle"))]
    pub fn row_size_style(&self) -> NsTableViewRowSizeStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableCellView.rowSizeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSizeStyle", set))]
    pub fn set_row_size_style(&self, value: NsTableViewRowSizeStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableCellView.draggingImageComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingImageComponents"))]
    pub fn dragging_image_components(&self) -> Vec<NsDraggingImageComponent> {
        match self.absent {}
    }

    /// `AppKit.NSTableCellView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTableCellView {
        let _ = frame_rect;
        main.never()
    }
}

impl NsTableCellView {
    /// `AppKit.NSTableCellView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTableCellView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableCellView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableCellView {
        main.never()
    }
}

/// `AppKit.NSTableColumn`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableColumn", main_actor)
)]
pub struct NsTableColumn {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableColumn {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableColumn {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableColumn> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableColumn) -> bool {
        let _ = other;
        match self.absent {}
    }
}
