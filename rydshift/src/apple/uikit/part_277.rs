// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSpringTimingParameters {
    /// `UIKit.UISpringTimingParameters.initialVelocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "initialVelocity"))]
    pub fn initial_velocity(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UISpringTimingParameters.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSpringTimingParameters {
        main.never()
    }

    /// `UIKit.UISpringTimingParameters.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSpringTimingParameters> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISpringTimingParameters.init(dampingRatio:initialVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dampingRatio:initialVelocity:)")
    )]
    pub fn with_damping_ratio_initial_velocity(
        main: MainThread,
        ratio: f64,
        velocity: CgVector,
    ) -> UiSpringTimingParameters {
        let _ = (ratio, velocity);
        main.never()
    }

    /// `UIKit.UISpringTimingParameters.init(mass:stiffness:damping:initialVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(mass:stiffness:damping:initialVelocity:)")
    )]
    pub fn with_mass_stiffness_damping_initial_velocity(
        main: MainThread,
        mass: f64,
        stiffness: f64,
        damping: f64,
        velocity: CgVector,
    ) -> UiSpringTimingParameters {
        let _ = (mass, stiffness, damping, velocity);
        main.never()
    }

    /// `UIKit.UISpringTimingParameters.init(dampingRatio:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(dampingRatio:)"))]
    pub fn with_damping_ratio(main: MainThread, ratio: f64) -> UiSpringTimingParameters {
        let _ = ratio;
        main.never()
    }

    /// `UIKit.UISpringTimingParameters.init(duration:bounce:initialVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(duration:bounce:initialVelocity:)")
    )]
    pub fn with_duration_bounce_initial_velocity(
        main: MainThread,
        duration: f64,
        bounce: f64,
        velocity: CgVector,
    ) -> UiSpringTimingParameters {
        let _ = (duration, bounce, velocity);
        main.never()
    }

    /// `UIKit.UISpringTimingParameters.init(duration:bounce:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(duration:bounce:)"))]
    pub fn with_duration_bounce(
        main: MainThread,
        duration: f64,
        bounce: f64,
    ) -> UiSpringTimingParameters {
        let _ = (duration, bounce);
        main.never()
    }
}

/// `UIKit.UIStackView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStackView", main_actor)
)]
pub struct UiStackView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStackView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStackView {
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

    /// The value, where `object` is a `UIKit.UIStackView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStackView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStackView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStackView {
    /// `UIKit.UIStackView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiStackView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIStackView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiStackView {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIStackView.init(arrangedSubviews:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(arrangedSubviews:)"))]
    pub fn with_arranged_subviews(main: MainThread, views: &[&UiView]) -> UiStackView {
        let _ = views;
        main.never()
    }

    /// `UIKit.UIStackView.arrangedSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangedSubviews"))]
    pub fn arranged_subviews(&self) -> Vec<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIStackView.addArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addArrangedSubview(_:)"))]
    pub fn add_arranged_subview(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIStackView.removeArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeArrangedSubview(_:)"))]
    pub fn remove_arranged_subview(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIStackView.insertArrangedSubview(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertArrangedSubview(_:at:)")
    )]
    pub fn insert_arranged_subview(&self, view: &UiView, stack_index: isize) {
        let _ = (view, stack_index);
        match self.absent {}
    }

    /// `UIKit.UIStackView.axis`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axis"))]
    pub fn axis(&self) -> NsLayoutConstraintAxis {
        match self.absent {}
    }

    /// Sets `UIKit.UIStackView.axis`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axis", set))]
    pub fn set_axis(&self, value: NsLayoutConstraintAxis) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.distribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distribution"))]
    pub fn distribution(&self) -> UiStackViewDistribution {
        match self.absent {}
    }
}
