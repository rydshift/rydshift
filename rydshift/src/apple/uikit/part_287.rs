// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarAppearance {
    /// `UIKit.UITabBarAppearance.stackedLayoutAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackedLayoutAppearance"))]
    pub fn stacked_layout_appearance(&self) -> UiTabBarItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.stackedLayoutAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "stackedLayoutAppearance", set)
    )]
    pub fn set_stacked_layout_appearance(&self, value: &UiTabBarItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.inlineLayoutAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inlineLayoutAppearance"))]
    pub fn inline_layout_appearance(&self) -> UiTabBarItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.inlineLayoutAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "inlineLayoutAppearance", set)
    )]
    pub fn set_inline_layout_appearance(&self, value: &UiTabBarItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.compactInlineLayoutAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactInlineLayoutAppearance")
    )]
    pub fn compact_inline_layout_appearance(&self) -> UiTabBarItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.compactInlineLayoutAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactInlineLayoutAppearance", set)
    )]
    pub fn set_compact_inline_layout_appearance(&self, value: &UiTabBarItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.selectionIndicatorTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionIndicatorTintColor")
    )]
    pub fn selection_indicator_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.selectionIndicatorTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionIndicatorTintColor", set)
    )]
    pub fn set_selection_indicator_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.selectionIndicatorImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndicatorImage"))]
    pub fn selection_indicator_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.selectionIndicatorImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionIndicatorImage", set)
    )]
    pub fn set_selection_indicator_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTabBarAppearance {
    /// `UIKit.UITabBarAppearance.stackedItemPositioning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackedItemPositioning"))]
    pub fn stacked_item_positioning(&self) -> UiTabBarItemPositioning {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.stackedItemPositioning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "stackedItemPositioning", set)
    )]
    pub fn set_stacked_item_positioning(&self, value: UiTabBarItemPositioning) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.stackedItemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackedItemWidth"))]
    pub fn stacked_item_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.stackedItemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackedItemWidth", set))]
    pub fn set_stacked_item_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.stackedItemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackedItemSpacing"))]
    pub fn stacked_item_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarAppearance.stackedItemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackedItemSpacing", set))]
    pub fn set_stacked_item_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabBarAppearance {
        main.never()
    }

    /// `UIKit.UITabBarAppearance.init(idiom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(idiom:)"))]
    pub fn with_idiom(main: MainThread, idiom: UiUserInterfaceIdiom) -> UiTabBarAppearance {
        let _ = idiom;
        main.never()
    }

    /// `UIKit.UITabBarAppearance.init(barAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(barAppearance:)"))]
    pub fn with_bar_appearance(
        main: MainThread,
        bar_appearance: &UiBarAppearance,
    ) -> UiTabBarAppearance {
        let _ = bar_appearance;
        main.never()
    }

    /// `UIKit.UITabBarAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiTabBarAppearance {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UITabBarController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarController", main_actor)
)]
pub struct UiTabBarController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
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

    /// The value, where `object` is a `UIKit.UITabBarController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
