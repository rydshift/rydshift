// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.updateConstraints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConstraints()"))]
    pub fn update_constraints(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.needsUpdateConstraints`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsUpdateConstraints"))]
    pub fn needs_update_constraints(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.needsUpdateConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "needsUpdateConstraints", set)
    )]
    pub fn set_needs_update_constraints(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.translatesAutoresizingMaskIntoConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "translatesAutoresizingMaskIntoConstraints")
    )]
    pub fn translates_autoresizing_mask_into_constraints(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.translatesAutoresizingMaskIntoConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "translatesAutoresizingMaskIntoConstraints", set)
    )]
    pub fn set_translates_autoresizing_mask_into_constraints(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.requiresConstraintBasedLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "requiresConstraintBasedLayout")
    )]
    pub fn requires_constraint_based_layout(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSView.alignmentRect(forFrame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignmentRect(forFrame:)"))]
    pub fn alignment_rect(&self, frame: CgRect) -> CgRect {
        let _ = frame;
        match self.absent {}
    }

    /// `AppKit.NSView.frame(forAlignmentRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(forAlignmentRect:)"))]
    pub fn frame_for_alignment_rect(&self, alignment_rect: CgRect) -> CgRect {
        let _ = alignment_rect;
        match self.absent {}
    }

    /// `AppKit.NSView.alignmentRectInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignmentRectInsets"))]
    pub fn alignment_rect_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// `AppKit.NSView.firstBaselineOffsetFromTop`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "firstBaselineOffsetFromTop")
    )]
    pub fn first_baseline_offset_from_top(&self) -> f64 {
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.lastBaselineOffsetFromBottom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lastBaselineOffsetFromBottom")
    )]
    pub fn last_baseline_offset_from_bottom(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSView.baselineOffsetFromBottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baselineOffsetFromBottom"))]
    pub fn baseline_offset_from_bottom(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSView.intrinsicContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intrinsicContentSize"))]
    pub fn intrinsic_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSView.invalidateIntrinsicContentSize()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateIntrinsicContentSize()")
    )]
    pub fn invalidate_intrinsic_content_size(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.contentHuggingPriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentHuggingPriority(for:)")
    )]
    pub fn content_hugging_priority(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintPriority {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSView.setContentHuggingPriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentHuggingPriority(_:for:)")
    )]
    pub fn set_content_hugging_priority(
        &self,
        priority: &NsLayoutConstraintPriority,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (priority, orientation);
        match self.absent {}
    }

    /// `AppKit.NSView.contentCompressionResistancePriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentCompressionResistancePriority(for:)")
    )]
    pub fn content_compression_resistance_priority(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintPriority {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSView.setContentCompressionResistancePriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentCompressionResistancePriority(_:for:)")
    )]
    pub fn set_content_compression_resistance_priority(
        &self,
        priority: &NsLayoutConstraintPriority,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (priority, orientation);
        match self.absent {}
    }

    /// `AppKit.NSView.isHorizontalContentSizeConstraintActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHorizontalContentSizeConstraintActive")
    )]
    pub fn is_horizontal_content_size_constraint_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.isHorizontalContentSizeConstraintActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHorizontalContentSizeConstraintActive", set)
    )]
    pub fn set_is_horizontal_content_size_constraint_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
