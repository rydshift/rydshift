// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIColor.Prominence`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIColor.Prominence"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiColorProminence {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primary"))]
    Primary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "secondary"))]
    Secondary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tertiary"))]
    Tertiary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "quaternary"))]
    Quaternary,
}

/// `UIKit.UIColorWell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIColorWell", main_actor)
)]
pub struct UiColorWell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiColorWell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiColorWell {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIColorWell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiColorWell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiColorWell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiColorWell {
    /// `UIKit.UIColorWell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIColorWell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIColorWell.supportsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlpha"))]
    pub fn supports_alpha(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIColorWell.supportsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlpha", set))]
    pub fn set_supports_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIColorWell.selectedColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColor"))]
    pub fn selected_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIColorWell.selectedColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColor", set))]
    pub fn set_selected_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIColorWell.supportsEyedropper`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "supportsEyedropper",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn supports_eyedropper(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIColorWell.supportsEyedropper`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "supportsEyedropper",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_supports_eyedropper(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIColorWell.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "maximumLinearExposure",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn maximum_linear_exposure(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIColorWell.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "maximumLinearExposure",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_maximum_linear_exposure(&self, since: SinceIos26_0Catalyst26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }
}

impl UiColorWell {
    /// `UIKit.UIColorWell.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiColorWell {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIColorWell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiColorWell> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIColorWell.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiColorWell {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIColorWell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiColorWell {
        main.never()
    }
}
