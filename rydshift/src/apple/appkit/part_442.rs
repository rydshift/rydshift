// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTextBlock {
    /// `AppKit.NSTextBlock.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextBlock {
        platform.never()
    }

    /// `AppKit.NSTextBlock.setValue(_:type:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:type:for:)"))]
    pub fn set_value(
        &self,
        val: f64,
        type_: NsTextBlockValueType,
        dimension: NsTextBlockDimension,
    ) {
        let _ = (val, type_, dimension);
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.value(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(for:)"))]
    pub fn value(&self, dimension: NsTextBlockDimension) -> f64 {
        let _ = dimension;
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.valueType(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "valueType(for:)"))]
    pub fn value_type(&self, dimension: NsTextBlockDimension) -> NsTextBlockValueType {
        let _ = dimension;
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.setContentWidth(_:type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setContentWidth(_:type:)"))]
    pub fn set_content_width(&self, val: f64, type_: NsTextBlockValueType) {
        let _ = (val, type_);
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.contentWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentWidth"))]
    pub fn content_width(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.contentWidthValueType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentWidthValueType"))]
    pub fn content_width_value_type(&self) -> NsTextBlockValueType {
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.setWidth(_:type:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWidth(_:type:for:)"))]
    pub fn set_width(&self, val: f64, type_: NsTextBlockValueType, layer: NsTextBlockLayer) {
        let _ = (val, type_, layer);
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.verticalAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalAlignment"))]
    pub fn vertical_alignment(&self) -> NsTextBlockVerticalAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextBlock.verticalAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalAlignment", set))]
    pub fn set_vertical_alignment(&self, value: NsTextBlockVerticalAlignment) {
        let _ = value;
        match self.absent {}
    }
}
