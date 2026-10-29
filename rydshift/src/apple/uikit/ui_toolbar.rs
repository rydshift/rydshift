// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIToolbar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIToolbar", main_actor))]
pub struct UiToolbar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolbar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolbar {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIToolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolbar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolbar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
