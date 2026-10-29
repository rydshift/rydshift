// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.rightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightAnchor"))]
    pub fn right_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.topAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topAnchor"))]
    pub fn top_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.bottomAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomAnchor"))]
    pub fn bottom_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.widthAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAnchor"))]
    pub fn width_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `AppKit.NSView.heightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAnchor"))]
    pub fn height_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `AppKit.NSView.centerXAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerXAnchor"))]
    pub fn center_x_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.centerYAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerYAnchor"))]
    pub fn center_y_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.firstBaselineAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstBaselineAnchor"))]
    pub fn first_baseline_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.lastBaselineAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastBaselineAnchor"))]
    pub fn last_baseline_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.constraints`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constraints"))]
    pub fn constraints(&self) -> Vec<NsLayoutConstraint> {
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.addConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addConstraint(_:)"))]
    pub fn add_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }

    /// `AppKit.NSView.addConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addConstraints(_:)"))]
    pub fn add_constraints(&self, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        match self.absent {}
    }

    /// `AppKit.NSView.removeConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraint(_:)"))]
    pub fn remove_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }

    /// `AppKit.NSView.removeConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraints(_:)"))]
    pub fn remove_constraints(&self, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        match self.absent {}
    }

    /// `AppKit.NSView.updateConstraintsForSubtreeIfNeeded()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateConstraintsForSubtreeIfNeeded()")
    )]
    pub fn update_constraints_for_subtree_if_needed(&self) {
        match self.absent {}
    }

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
}

impl NsView {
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
}
