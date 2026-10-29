// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFieldBehavior {
    /// Sets `UIKit.UIFieldBehavior.falloff`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "falloff", set))]
    pub fn set_falloff(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.minimumRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumRadius"))]
    pub fn minimum_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.minimumRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumRadius", set))]
    pub fn set_minimum_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction"))]
    pub fn direction(&self) -> CgVector {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction", set))]
    pub fn set_direction(&self, value: CgVector) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.smoothness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smoothness"))]
    pub fn smoothness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.smoothness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smoothness", set))]
    pub fn set_smoothness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.animationSpeed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationSpeed"))]
    pub fn animation_speed(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.animationSpeed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationSpeed", set))]
    pub fn set_animation_speed(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.dragField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "dragField()"))]
    pub fn drag_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }
}

impl UiFieldBehavior {
    /// `UIKit.UIFieldBehavior.vortexField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "vortexField()"))]
    pub fn vortex_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.radialGravityField(position:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "radialGravityField(position:)")
    )]
    pub fn radial_gravity_field(main: MainThread, position: CgPoint) -> UiFieldBehavior {
        let _ = position;
        main.never()
    }

    /// `UIKit.UIFieldBehavior.linearGravityField(direction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "linearGravityField(direction:)")
    )]
    pub fn linear_gravity_field(main: MainThread, direction: CgVector) -> UiFieldBehavior {
        let _ = direction;
        main.never()
    }

    /// `UIKit.UIFieldBehavior.velocityField(direction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "velocityField(direction:)")
    )]
    pub fn velocity_field(main: MainThread, direction: CgVector) -> UiFieldBehavior {
        let _ = direction;
        main.never()
    }

    /// `UIKit.UIFieldBehavior.noiseField(smoothness:animationSpeed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "noiseField(smoothness:animationSpeed:)")
    )]
    pub fn noise_field(main: MainThread, smoothness: f64, speed: f64) -> UiFieldBehavior {
        let _ = (smoothness, speed);
        main.never()
    }

    /// `UIKit.UIFieldBehavior.turbulenceField(smoothness:animationSpeed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "turbulenceField(smoothness:animationSpeed:)")
    )]
    pub fn turbulence_field(main: MainThread, smoothness: f64, speed: f64) -> UiFieldBehavior {
        let _ = (smoothness, speed);
        main.never()
    }

    /// `UIKit.UIFieldBehavior.springField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "springField()"))]
    pub fn spring_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.electricField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "electricField()"))]
    pub fn electric_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.magneticField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "magneticField()"))]
    pub fn magnetic_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.field(evaluationBlock:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "field(evaluationBlock:)", callback = "main")
    )]
    pub fn field(main: MainThread, block: UiFieldBehaviorFieldBlock) -> UiFieldBehavior {
        let _ = block;
        main.never()
    }
}

impl UiFieldBehavior {
    /// `UIKit.UIFieldBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFieldBehavior {
        main.never()
    }
}

/// `UIKit.UIFindInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFindInteraction", main_actor)
)]
pub struct UiFindInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFindInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFindInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFindInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFindInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
