// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.restorationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "restorationIdentifier"))]
    pub fn restoration_identifier(&self) -> Option<String> {
        match self.absent {}
    }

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
}

impl UiView {
    /// Sets `UIKit.UIView.minimumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumContentSizeCategory", set)
    )]
    pub fn set_minimum_content_size_category(&self, value: Option<&UiContentSizeCategory>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.maximumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumContentSizeCategory")
    )]
    pub fn maximum_content_size_category(&self) -> Option<UiContentSizeCategory> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.maximumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumContentSizeCategory", set)
    )]
    pub fn set_maximum_content_size_category(&self, value: Option<&UiContentSizeCategory>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.appliedContentSizeCategoryLimitsDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appliedContentSizeCategoryLimitsDescription")
    )]
    pub fn applied_content_size_category_limits_description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIView.updateTraitsIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateTraitsIfNeeded()"))]
    pub fn update_traits_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.effectiveRadius(corner:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "effectiveRadius(corner:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn effective_radius(&self, since: SinceIos26_0Catalyst26_0, corner: UiRectCorner) -> f64 {
        let _ = (since, corner);
        match self.absent {}
    }

    /// `UIKit.UIView.noIntrinsicMetric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noIntrinsicMetric"))]
    pub fn no_intrinsic_metric(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIView.layoutFittingCompressedSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutFittingCompressedSize")
    )]
    pub fn layout_fitting_compressed_size(main: MainThread) -> CgSize {
        main.never()
    }

    /// `UIKit.UIView.layoutFittingExpandedSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutFittingExpandedSize")
    )]
    pub fn layout_fitting_expanded_size(main: MainThread) -> CgSize {
        main.never()
    }

    /// `UIKit.UIView.showsLargeContentViewer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsLargeContentViewer"))]
    pub fn shows_large_content_viewer(&self) -> bool {
        match self.absent {}
    }
}
