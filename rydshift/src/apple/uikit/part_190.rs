// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImpactFeedbackGenerator {
    /// `UIKit.UIImpactFeedbackGenerator.init(style:view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:view:)"))]
    pub fn with_style_view(
        main: MainThread,
        style: UiImpactFeedbackGeneratorFeedbackStyle,
        view: &UiView,
    ) -> UiImpactFeedbackGenerator {
        let _ = (style, view);
        main.never()
    }

    /// `UIKit.UIImpactFeedbackGenerator.impactOccurred()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "impactOccurred()"))]
    pub fn impact_occurred(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImpactFeedbackGenerator.impactOccurred(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "impactOccurred(at:)"))]
    pub fn impact_occurred_at(&self, location: CgPoint) {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.UIImpactFeedbackGenerator.impactOccurred(intensity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "impactOccurred(intensity:)"))]
    pub fn impact_occurred_intensity(&self, intensity: f64) {
        let _ = intensity;
        match self.absent {}
    }

    /// `UIKit.UIImpactFeedbackGenerator.impactOccurred(intensity:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "impactOccurred(intensity:at:)")
    )]
    pub fn impact_occurred_intensity_at(&self, intensity: f64, location: CgPoint) {
        let _ = (intensity, location);
        match self.absent {}
    }

    /// `UIKit.UIImpactFeedbackGenerator.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiImpactFeedbackGenerator {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIImpactFeedbackGenerator.FeedbackStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIImpactFeedbackGenerator.FeedbackStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImpactFeedbackGeneratorFeedbackStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "heavy"))]
    Heavy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "soft"))]
    Soft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rigid"))]
    Rigid,
}

/// `UIKit.UIInputView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIInputView", main_actor)
)]
pub struct UiInputView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiInputView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiInputView {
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

    /// The value, where `object` is a `UIKit.UIInputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiInputView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiInputView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiInputView {
    /// `UIKit.UIInputView.inputViewStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputViewStyle"))]
    pub fn input_view_style(&self) -> UiInputViewStyle {
        match self.absent {}
    }

    /// `UIKit.UIInputView.allowsSelfSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsSelfSizing"))]
    pub fn allows_self_sizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIInputView.allowsSelfSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsSelfSizing", set))]
    pub fn set_allows_self_sizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIInputView.init(frame:inputViewStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:inputViewStyle:)"))]
    pub fn with_frame_input_view_style(
        main: MainThread,
        frame: CgRect,
        input_view_style: UiInputViewStyle,
    ) -> UiInputView {
        let _ = (frame, input_view_style);
        main.never()
    }

    /// `UIKit.UIInputView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiInputView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIInputView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiInputView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIInputView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiInputView {
        main.never()
    }
}

/// `UIKit.UIInputViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIInputViewController", main_actor)
)]
pub struct UiInputViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiInputViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiInputViewController {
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

    /// The value, where `object` is a `UIKit.UIInputViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiInputViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiInputViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
