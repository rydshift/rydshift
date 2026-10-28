// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiToolTipInteraction {
    /// `UIKit.UIToolTipInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.defaultToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultToolTip"))]
    pub fn default_tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.defaultToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultToolTip", set))]
    pub fn set_default_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiToolTipInteraction {
        main.never()
    }

    /// `UIKit.UIToolTipInteraction.init(defaultToolTip:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(defaultToolTip:)"))]
    pub fn with_default_tool_tip(main: MainThread, default_tool_tip: &str) -> UiToolTipInteraction {
        let _ = default_tool_tip;
        main.never()
    }

    /// `UIKit.UIToolTipInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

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
