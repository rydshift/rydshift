// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.invalidateIntrinsicContentSize()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateIntrinsicContentSize()")
    )]
    pub fn invalidate_intrinsic_content_size(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.contentHuggingPriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentHuggingPriority(for:)")
    )]
    pub fn content_hugging_priority(&self, axis: NsLayoutConstraintAxis) -> UiLayoutPriority {
        let _ = axis;
        match self.absent {}
    }

    /// `UIKit.UIView.setContentHuggingPriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentHuggingPriority(_:for:)")
    )]
    pub fn set_content_hugging_priority(
        &self,
        priority: &UiLayoutPriority,
        axis: NsLayoutConstraintAxis,
    ) {
        let _ = (priority, axis);
        match self.absent {}
    }

    /// `UIKit.UIView.contentCompressionResistancePriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentCompressionResistancePriority(for:)")
    )]
    pub fn content_compression_resistance_priority(
        &self,
        axis: NsLayoutConstraintAxis,
    ) -> UiLayoutPriority {
        let _ = axis;
        match self.absent {}
    }

    /// `UIKit.UIView.setContentCompressionResistancePriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentCompressionResistancePriority(_:for:)")
    )]
    pub fn set_content_compression_resistance_priority(
        &self,
        priority: &UiLayoutPriority,
        axis: NsLayoutConstraintAxis,
    ) {
        let _ = (priority, axis);
        match self.absent {}
    }

    /// `UIKit.UIView.systemLayoutSizeFitting(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "systemLayoutSizeFitting(_:)"))]
    pub fn system_layout_size_fitting(&self, target_size: CgSize) -> CgSize {
        let _ = target_size;
        match self.absent {}
    }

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
}

impl UiView {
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
}
