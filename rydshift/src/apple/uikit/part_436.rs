// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiToolbar {
    /// `UIKit.UIToolbar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle"))]
    pub fn bar_style(&self) -> UiBarStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle", set))]
    pub fn set_bar_style(&self, value: UiBarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Option<Vec<UiBarButtonItem>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items", set))]
    pub fn set_items(&self, value: Option<&[&UiBarButtonItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent"))]
    pub fn is_translucent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent", set))]
    pub fn set_is_translucent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.setItems(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setItems(_:animated:)"))]
    pub fn set_items_animated(&self, items: Option<&[&UiBarButtonItem]>, animated: bool) {
        let _ = (items, animated);
        match self.absent {}
    }

    /// `UIKit.UIToolbar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor"))]
    pub fn bar_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}

impl UiToolbar {
    /// Sets `UIKit.UIToolbar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor", set))]
    pub fn set_bar_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.setBackgroundImage(_:forToolbarPosition:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundImage(_:forToolbarPosition:barMetrics:)")
    )]
    pub fn set_background_image(
        &self,
        background_image: Option<&UiImage>,
        top_or_bottom: UiBarPosition,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, top_or_bottom, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIToolbar.backgroundImage(forToolbarPosition:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundImage(forToolbarPosition:barMetrics:)")
    )]
    pub fn background_image(
        &self,
        top_or_bottom: UiBarPosition,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (top_or_bottom, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIToolbar.setShadowImage(_:forToolbarPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setShadowImage(_:forToolbarPosition:)")
    )]
    pub fn set_shadow_image(&self, shadow_image: Option<&UiImage>, top_or_bottom: UiBarPosition) {
        let _ = (shadow_image, top_or_bottom);
        match self.absent {}
    }

    /// `UIKit.UIToolbar.shadowImage(forToolbarPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shadowImage(forToolbarPosition:)")
    )]
    pub fn shadow_image(&self, top_or_bottom: UiBarPosition) -> Option<UiImage> {
        let _ = top_or_bottom;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance"))]
    pub fn standard_appearance(&self) -> UiToolbarAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance", set))]
    pub fn set_standard_appearance(&self, value: &UiToolbarAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance"))]
    pub fn compact_appearance(&self) -> Option<UiToolbarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance", set))]
    pub fn set_compact_appearance(&self, value: Option<&UiToolbarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance"))]
    pub fn scroll_edge_appearance(&self) -> Option<UiToolbarAppearance> {
        match self.absent {}
    }
}

impl UiToolbar {
    /// Sets `UIKit.UIToolbar.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance", set))]
    pub fn set_scroll_edge_appearance(&self, value: Option<&UiToolbarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance")
    )]
    pub fn compact_scroll_edge_appearance(&self) -> Option<UiToolbarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance", set)
    )]
    pub fn set_compact_scroll_edge_appearance(&self, value: Option<&UiToolbarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiToolbarDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiToolbarDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbar.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiToolbar {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIToolbar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiToolbar> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIToolbar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiToolbar {
        main.never()
    }

    /// `UIKit.UIToolbar.barPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barPosition"))]
    pub fn bar_position(&self) -> UiBarPosition {
        match self.absent {}
    }
}
