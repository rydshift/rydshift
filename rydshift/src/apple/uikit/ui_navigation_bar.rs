// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINavigationBar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINavigationBar", main_actor)
)]
pub struct UiNavigationBar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNavigationBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNavigationBar {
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

    /// The value, where `object` is a `UIKit.UINavigationBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNavigationBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNavigationBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiNavigationBar {
    /// `UIKit.UINavigationBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle"))]
    pub fn bar_style(&self) -> UiBarStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle", set))]
    pub fn set_bar_style(&self, value: UiBarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiNavigationBarDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiNavigationBarDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent"))]
    pub fn is_translucent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent", set))]
    pub fn set_is_translucent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.pushItem(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pushItem(_:animated:)"))]
    pub fn push_item(&self, item: &UiNavigationItem, animated: bool) {
        let _ = (item, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.popItem(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "popItem(animated:)"))]
    pub fn pop_item(&self, animated: bool) -> Option<UiNavigationItem> {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.topItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topItem"))]
    pub fn top_item(&self) -> Option<UiNavigationItem> {
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.backItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backItem"))]
    pub fn back_item(&self) -> Option<UiNavigationItem> {
        match self.absent {}
    }
}

impl UiNavigationBar {
    /// `UIKit.UINavigationBar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Option<Vec<UiNavigationItem>> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items", set))]
    pub fn set_items(&self, value: Option<&[&UiNavigationItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.setItems(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setItems(_:animated:)"))]
    pub fn set_items_animated(&self, items: Option<&[&UiNavigationItem]>, animated: bool) {
        let _ = (items, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.prefersLargeTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersLargeTitles"))]
    pub fn prefers_large_titles(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.prefersLargeTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersLargeTitles", set))]
    pub fn set_prefers_large_titles(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.currentNSToolbarSection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentNSToolbarSection"))]
    pub fn current_ns_toolbar_section(&self) -> UiNavigationBarNsToolbarSection {
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.behavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavioralStyle"))]
    pub fn behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.preferredBehavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredBehavioralStyle"))]
    pub fn preferred_behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.preferredBehavioralStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredBehavioralStyle", set)
    )]
    pub fn set_preferred_behavioral_style(&self, value: UiBehavioralStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}
