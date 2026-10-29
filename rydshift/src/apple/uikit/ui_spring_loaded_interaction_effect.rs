// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISpringLoadedInteractionEffect`, which a type conforms to through an adapter: `AnyUiSpringLoadedInteractionEffect::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISpringLoadedInteractionEffect")
)]
pub trait UiSpringLoadedInteractionEffect: Sized + 'static {
    /// `UIKit.UISpringLoadedInteractionEffect.interaction(_:didChangeWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "interaction(_:didChangeWith:)")
    )]
    fn interaction(
        &self,
        main: MainThread,
        interaction: UiSpringLoadedInteraction,
        context: AnyUiSpringLoadedInteractionContext,
    );
}

/// `UIKit.UISpringLoadedInteractionEffectState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISpringLoadedInteractionEffectState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSpringLoadedInteractionEffectState(pub isize);

impl UiSpringLoadedInteractionEffectState {
    /// `UIKit.UISpringLoadedInteractionEffectState.inactive`.
    pub const INACTIVE: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(0);

    /// `UIKit.UISpringLoadedInteractionEffectState.possible`.
    pub const POSSIBLE: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(1);

    /// `UIKit.UISpringLoadedInteractionEffectState.activating`.
    pub const ACTIVATING: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(2);

    /// `UIKit.UISpringLoadedInteractionEffectState.activated`.
    pub const ACTIVATED: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(3);
}

/// `any UIKit.UISpringLoadedInteractionSupporting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISpringLoadedInteractionSupporting", main_actor)
)]
pub struct AnyUiSpringLoadedInteractionSupporting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSpringLoadedInteractionSupporting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionSupporting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSpringLoadedInteractionSupporting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UISpringTimingParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISpringTimingParameters", main_actor)
)]
pub struct UiSpringTimingParameters {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSpringTimingParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSpringTimingParameters {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISpringTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSpringTimingParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSpringTimingParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `UIKit.UISpringTimingParameters.timingCurveType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timingCurveType"))]
    pub fn timing_curve_type(&self) -> UiTimingCurveType {
        match self.absent {}
    }

    /// `UIKit.UISpringTimingParameters.cubicTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cubicTimingParameters"))]
    pub fn cubic_timing_parameters(&self) -> Option<UiCubicTimingParameters> {
        match self.absent {}
    }
}

impl UiSpringTimingParameters {
    /// `UIKit.UISpringTimingParameters.springTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "springTimingParameters"))]
    pub fn spring_timing_parameters(&self) -> Option<UiSpringTimingParameters> {
        match self.absent {}
    }

    /// `UIKit.UISpringTimingParameters.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}
