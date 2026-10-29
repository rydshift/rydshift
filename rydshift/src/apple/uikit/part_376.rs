// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSwitchStyle {
    /// `UIKit.UISwitch.Style.automatic`.
    pub const AUTOMATIC: UiSwitchStyle = UiSwitchStyle(0);

    /// `UIKit.UISwitch.Style.checkbox`.
    pub const CHECKBOX: UiSwitchStyle = UiSwitchStyle(1);

    /// `UIKit.UISwitch.Style.sliding`.
    pub const SLIDING: UiSwitchStyle = UiSwitchStyle(2);
}

/// `UIKit.UISymbolEffectCompletionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISymbolEffectCompletionContext")
)]
pub struct UiSymbolEffectCompletionContext {
    pub(crate) absent: Absent,
}

impl Clone for UiSymbolEffectCompletionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSymbolEffectCompletionContext {
    /// `UIKit.UISymbolEffectCompletionContext.isFinished`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinished", main_actor))]
    pub fn is_finished(&self, main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UITab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITab", main_actor))]
pub struct UiTab {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTab {
    /// `UIKit.UITab.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UITab.isEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEnabled", available = "iOS 18.4, macCatalyst 18.4")
    )]
    pub fn is_enabled(&self, since: SinceIos18_4Catalyst18_4) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITab.isEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isEnabled",
            set,
            available = "iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn set_is_enabled(&self, since: SinceIos18_4Catalyst18_4, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UITab.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.badgeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeValue"))]
    pub fn badge_value(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiTab {
    /// Sets `UIKit.UITab.badgeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeValue", set))]
    pub fn set_badge_value(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.preferredPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredPlacement"))]
    pub fn preferred_placement(&self) -> UiTabPlacement {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.preferredPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredPlacement", set))]
    pub fn set_preferred_placement(&self, value: UiTabPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<UiTabGroup> {
        match self.absent {}
    }

    /// `UIKit.UITab.tabBarController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarController"))]
    pub fn tab_bar_controller(&self) -> Option<UiTabBarController> {
        match self.absent {}
    }

    /// `UIKit.UITab.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UITab.managingTabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "managingTabGroup"))]
    pub fn managing_tab_group(&self) -> Option<UiTabGroup> {
        match self.absent {}
    }

    /// `UIKit.UITab.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.isHiddenByDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHiddenByDefault"))]
    pub fn is_hidden_by_default(&self) -> bool {
        match self.absent {}
    }
}
