// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewPropertyAnimator {
    /// `UIKit.UIViewPropertyAnimator.pausesOnCompletion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pausesOnCompletion"))]
    pub fn pauses_on_completion(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.pausesOnCompletion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pausesOnCompletion", set))]
    pub fn set_pauses_on_completion(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.flushUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "flushUpdates", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn flush_updates(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.flushUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "flushUpdates",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_flush_updates(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.addAnimations(_:delayFactor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAnimations(_:delayFactor:)", callback = "main")
    )]
    pub fn add_animations_delay_factor(&self, animation: Box<dyn FnMut()>, delay_factor: f64) {
        let _ = (animation, delay_factor);
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.addAnimations(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAnimations(_:)", callback = "main")
    )]
    pub fn add_animations(&self, animation: Box<dyn FnMut()>) {
        let _ = animation;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.addCompletion(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addCompletion(_:)", callback = "main")
    )]
    pub fn add_completion(&self, completion: Box<dyn FnMut(UiViewAnimatingPosition)>) {
        let _ = completion;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewPropertyAnimator {
        main.never()
    }
}

/// `UIKit.UIView.SystemAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIView.SystemAnimation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewSystemAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "delete"))]
    Delete,
}

/// `UIKit.UIView.TintAdjustmentMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIView.TintAdjustmentMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewTintAdjustmentMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dimmed"))]
    Dimmed,
}

/// `UIKit.UIVisualEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVisualEffect", main_actor)
)]
pub struct UiVisualEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVisualEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVisualEffect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIVisualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVisualEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVisualEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiVisualEffect {
    /// `UIKit.UIVisualEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiVisualEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIVisualEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiVisualEffect {
        main.never()
    }
}

/// `UIKit.UIVisualEffectView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVisualEffectView", main_actor)
)]
pub struct UiVisualEffectView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVisualEffectView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVisualEffectView {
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

    /// The value, where `object` is a `UIKit.UIVisualEffectView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVisualEffectView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVisualEffectView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
