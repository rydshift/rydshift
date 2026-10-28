// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiToolbarAppearance {
    /// `UIKit.UIToolbarAppearance.buttonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonAppearance"))]
    pub fn button_appearance(&self) -> UiBarButtonItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbarAppearance.buttonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonAppearance", set))]
    pub fn set_button_appearance(&self, value: &UiBarButtonItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbarAppearance.prominentButtonAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prominentButtonAppearance",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn prominent_button_appearance(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiBarButtonItemAppearance {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbarAppearance.prominentButtonAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prominentButtonAppearance",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_prominent_button_appearance(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: &UiBarButtonItemAppearance,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIToolbarAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiToolbarAppearance {
        main.never()
    }

    /// `UIKit.UIToolbarAppearance.init(idiom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(idiom:)"))]
    pub fn with_idiom(main: MainThread, idiom: UiUserInterfaceIdiom) -> UiToolbarAppearance {
        let _ = idiom;
        main.never()
    }

    /// `UIKit.UIToolbarAppearance.init(barAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(barAppearance:)"))]
    pub fn with_bar_appearance(
        main: MainThread,
        bar_appearance: &UiBarAppearance,
    ) -> UiToolbarAppearance {
        let _ = bar_appearance;
        main.never()
    }

    /// `UIKit.UIToolbarAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiToolbarAppearance {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UITouch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITouch", main_actor))]
pub struct UiTouch {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTouch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTouch {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTouch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTouch) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTouch {
    /// `UIKit.UITouch.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> UiTouchPhase {
        match self.absent {}
    }

    /// `UIKit.UITouch.tapCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tapCount"))]
    pub fn tap_count(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UITouch.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> UiTouchTouchType {
        match self.absent {}
    }

    /// `UIKit.UITouch.majorRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "majorRadius"))]
    pub fn major_radius(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.majorRadiusTolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "majorRadiusTolerance"))]
    pub fn major_radius_tolerance(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<UiWindow> {
        match self.absent {}
    }

    /// `UIKit.UITouch.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UITouch.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Option<Vec<UiGestureRecognizer>> {
        match self.absent {}
    }

    /// `UIKit.UITouch.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }
}
