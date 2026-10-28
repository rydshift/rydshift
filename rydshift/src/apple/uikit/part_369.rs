// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIToolbarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIToolbarAppearance", main_actor)
)]
pub struct UiToolbarAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolbarAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolbarAppearance {
    /// The value as a `UIKit.UIBarAppearance`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_bar_appearance(&self) -> UiBarAppearance {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIToolbarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolbarAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolbarAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}
