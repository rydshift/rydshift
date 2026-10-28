// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTextBlock {
    /// `AppKit.NSTextBlock.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextBlock.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.setBorderColor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBorderColor(_:)"))]
    pub fn set_border_color(&self, color: Option<&NsColor>) {
        let _ = color;
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.rectForLayout(at:in:textContainer:characterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rectForLayout(at:in:textContainer:characterRange:)")
    )]
    pub fn rect_for_layout(
        &self,
        starting_point: CgPoint,
        rect: CgRect,
        text_container: &NsTextContainer,
        char_range: NsRange,
    ) -> CgRect {
        let _ = (starting_point, rect, text_container, char_range);
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.boundsRect(forContentRect:in:textContainer:characterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "boundsRect(forContentRect:in:textContainer:characterRange:)"
        )
    )]
    pub fn bounds_rect(
        &self,
        content_rect: CgRect,
        rect: CgRect,
        text_container: &NsTextContainer,
        char_range: NsRange,
    ) -> CgRect {
        let _ = (content_rect, rect, text_container, char_range);
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.drawBackground(withFrame:in:characterRange:layoutManager:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "drawBackground(withFrame:in:characterRange:layoutManager:)"
        )
    )]
    pub fn draw_background(
        &self,
        frame_rect: CgRect,
        control_view: &NsView,
        char_range: NsRange,
        layout_manager: &NsLayoutManager,
    ) {
        let _ = (frame_rect, control_view, char_range, layout_manager);
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextBlock> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextBlock.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextBlock.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTextBlock.Dimension`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTextBlock.Dimension"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextBlockDimension {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "width"))]
    Width,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minimumWidth"))]
    MinimumWidth,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "maximumWidth"))]
    MaximumWidth,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "height"))]
    Height,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minimumHeight"))]
    MinimumHeight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "maximumHeight"))]
    MaximumHeight,
}
