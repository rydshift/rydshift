// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINavigationBarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINavigationBarAppearance", main_actor)
)]
pub struct UiNavigationBarAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNavigationBarAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNavigationBarAppearance {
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

    /// The value, where `object` is a `UIKit.UINavigationBarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNavigationBarAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNavigationBarAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiNavigationBarAppearance {
    /// `UIKit.UINavigationBarAppearance.titlePositionAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePositionAdjustment"))]
    pub fn title_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBarAppearance.titlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePositionAdjustment", set)
    )]
    pub fn set_title_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBarAppearance.buttonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonAppearance"))]
    pub fn button_appearance(&self) -> UiBarButtonItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBarAppearance.buttonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonAppearance", set))]
    pub fn set_button_appearance(&self, value: &UiBarButtonItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBarAppearance.prominentButtonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prominentButtonAppearance"))]
    pub fn prominent_button_appearance(&self) -> UiBarButtonItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBarAppearance.prominentButtonAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prominentButtonAppearance", set)
    )]
    pub fn set_prominent_button_appearance(&self, value: &UiBarButtonItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBarAppearance.backButtonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backButtonAppearance"))]
    pub fn back_button_appearance(&self) -> UiBarButtonItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBarAppearance.backButtonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backButtonAppearance", set))]
    pub fn set_back_button_appearance(&self, value: &UiBarButtonItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBarAppearance.backIndicatorImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backIndicatorImage"))]
    pub fn back_indicator_image(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UINavigationBarAppearance.backIndicatorTransitionMaskImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backIndicatorTransitionMaskImage")
    )]
    pub fn back_indicator_transition_mask_image(&self) -> UiImage {
        match self.absent {}
    }
}

impl UiNavigationBarAppearance {
    /// `UIKit.UINavigationBarAppearance.setBackIndicatorImage(_:transitionMaskImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackIndicatorImage(_:transitionMaskImage:)")
    )]
    pub fn set_back_indicator_image(
        &self,
        back_indicator_image: Option<&UiImage>,
        back_indicator_transition_mask_image: Option<&UiImage>,
    ) {
        let _ = (back_indicator_image, back_indicator_transition_mask_image);
        match self.absent {}
    }

    /// `UIKit.UINavigationBarAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNavigationBarAppearance {
        main.never()
    }

    /// `UIKit.UINavigationBarAppearance.init(idiom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(idiom:)"))]
    pub fn with_idiom(main: MainThread, idiom: UiUserInterfaceIdiom) -> UiNavigationBarAppearance {
        let _ = idiom;
        main.never()
    }

    /// `UIKit.UINavigationBarAppearance.init(barAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(barAppearance:)"))]
    pub fn with_bar_appearance(
        main: MainThread,
        bar_appearance: &UiBarAppearance,
    ) -> UiNavigationBarAppearance {
        let _ = bar_appearance;
        main.never()
    }

    /// `UIKit.UINavigationBarAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiNavigationBarAppearance {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UINavigationBar.NSToolbarSection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINavigationBar.NSToolbarSection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiNavigationBarNsToolbarSection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebar"))]
    Sidebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementary"))]
    Supplementary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "content"))]
    Content,
}
