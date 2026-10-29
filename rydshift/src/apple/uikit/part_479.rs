// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.systemLayoutSizeFitting(_:withHorizontalFittingPriority:verticalFittingPriority:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "systemLayoutSizeFitting(_:withHorizontalFittingPriority:verticalFittingPriority:)"
        )
    )]
    pub fn system_layout_size_fitting_with_horizontal_fitting_priority_vertical_fitting_priority(
        &self,
        target_size: CgSize,
        horizontal_fitting_priority: &UiLayoutPriority,
        vertical_fitting_priority: &UiLayoutPriority,
    ) -> CgSize {
        let _ = (
            target_size,
            horizontal_fitting_priority,
            vertical_fitting_priority,
        );
        match self.absent {}
    }

    /// `UIKit.UIView.layoutGuides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutGuides"))]
    pub fn layout_guides(&self) -> Vec<UiLayoutGuide> {
        match self.absent {}
    }

    /// `UIKit.UIView.addLayoutGuide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLayoutGuide(_:)"))]
    pub fn add_layout_guide(&self, layout_guide: &UiLayoutGuide) {
        let _ = layout_guide;
        match self.absent {}
    }

    /// `UIKit.UIView.removeLayoutGuide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLayoutGuide(_:)"))]
    pub fn remove_layout_guide(&self, layout_guide: &UiLayoutGuide) {
        let _ = layout_guide;
        match self.absent {}
    }

    /// `UIKit.UIView.leadingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingAnchor"))]
    pub fn leading_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.trailingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingAnchor"))]
    pub fn trailing_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.leftAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftAnchor"))]
    pub fn left_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.rightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightAnchor"))]
    pub fn right_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.topAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topAnchor"))]
    pub fn top_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.bottomAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomAnchor"))]
    pub fn bottom_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.widthAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAnchor"))]
    pub fn width_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.UIView.heightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAnchor"))]
    pub fn height_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.UIView.centerXAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerXAnchor"))]
    pub fn center_x_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.centerYAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerYAnchor"))]
    pub fn center_y_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.firstBaselineAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstBaselineAnchor"))]
    pub fn first_baseline_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.lastBaselineAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastBaselineAnchor"))]
    pub fn last_baseline_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UIView.constraintsAffectingLayout(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraintsAffectingLayout(for:)")
    )]
    pub fn constraints_affecting_layout(
        &self,
        axis: NsLayoutConstraintAxis,
    ) -> Vec<NsLayoutConstraint> {
        let _ = axis;
        match self.absent {}
    }

    /// `UIKit.UIView.hasAmbiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAmbiguousLayout"))]
    pub fn has_ambiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIView.exerciseAmbiguityInLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "exerciseAmbiguityInLayout()"))]
    pub fn exercise_ambiguity_in_layout(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.restorationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "restorationIdentifier"))]
    pub fn restoration_identifier(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiView {
    /// Sets `UIKit.UIView.restorationIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "restorationIdentifier", set)
    )]
    pub fn set_restoration_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.encodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:)")
    )]
    pub fn encode_restorable_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIView.decodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeRestorableState(with:)")
    )]
    pub fn decode_restorable_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIView.snapshotView(afterScreenUpdates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "snapshotView(afterScreenUpdates:)")
    )]
    pub fn snapshot_view(&self, after_updates: bool) -> Option<UiView> {
        let _ = after_updates;
        match self.absent {}
    }

    /// `UIKit.UIView.resizableSnapshotView(from:afterScreenUpdates:withCapInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "resizableSnapshotView(from:afterScreenUpdates:withCapInsets:)"
        )
    )]
    pub fn resizable_snapshot_view(
        &self,
        rect: CgRect,
        after_updates: bool,
        cap_insets: UiEdgeInsets,
    ) -> Option<UiView> {
        let _ = (rect, after_updates, cap_insets);
        match self.absent {}
    }

    /// `UIKit.UIView.drawHierarchy(in:afterScreenUpdates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawHierarchy(in:afterScreenUpdates:)")
    )]
    pub fn draw_hierarchy(&self, rect: CgRect, after_updates: bool) -> bool {
        let _ = (rect, after_updates);
        match self.absent {}
    }

    /// `UIKit.UIView.overrideUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overrideUserInterfaceStyle")
    )]
    pub fn override_user_interface_style(&self) -> UiUserInterfaceStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.overrideUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overrideUserInterfaceStyle", set)
    )]
    pub fn set_override_user_interface_style(&self, value: UiUserInterfaceStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.minimumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumContentSizeCategory")
    )]
    pub fn minimum_content_size_category(&self) -> Option<UiContentSizeCategory> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.minimumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumContentSizeCategory", set)
    )]
    pub fn set_minimum_content_size_category(&self, value: Option<&UiContentSizeCategory>) {
        let _ = value;
        match self.absent {}
    }
}
