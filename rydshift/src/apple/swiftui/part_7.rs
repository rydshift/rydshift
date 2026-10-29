// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AlternatingRowBackgroundBehavior {
    /// `SwiftUI.AlternatingRowBackgroundBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> AlternatingRowBackgroundBehavior {
        platform.never()
    }

    /// `SwiftUI.AlternatingRowBackgroundBehavior.enabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enabled", available = "macOS 15.0")
    )]
    pub fn enabled(platform: Platform) -> AlternatingRowBackgroundBehavior {
        platform.never()
    }

    /// `SwiftUI.AlternatingRowBackgroundBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", available = "macOS 15.0")
    )]
    pub fn disabled(platform: Platform) -> AlternatingRowBackgroundBehavior {
        platform.never()
    }

    /// `SwiftUI.AlternatingRowBackgroundBehavior.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", available = "macOS 15.0")
    )]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.Anchor`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Anchor"))]
pub struct Anchor<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for Anchor<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

/// `SwiftUI.Anchor.Source`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Anchor.Source"))]
pub struct AnchorSource<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for AnchorSource<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

/// `SwiftUI.Angle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Angle"))]
pub struct Angle {
    pub(crate) absent: Absent,
}

impl Clone for Angle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Angle {
    /// `SwiftUI.Angle.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.Angle.negate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "negate()"))]
    pub fn negate(&mut self) {
        match self.absent {}
    }

    /// `SwiftUI.Angle.radians`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "radians"))]
    pub fn radians(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Angle.radians`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "radians", set))]
    pub fn set_radians(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Angle.degrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "degrees"))]
    pub fn degrees(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Angle.degrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "degrees", set))]
    pub fn set_degrees(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Angle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Angle {
        platform.never()
    }

    /// `SwiftUI.Angle.init(radians:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(radians:)"))]
    pub fn with_radians(platform: Platform, radians: f64) -> Angle {
        let _ = radians;
        platform.never()
    }

    /// `SwiftUI.Angle.init(degrees:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(degrees:)"))]
    pub fn with_degrees(platform: Platform, degrees: f64) -> Angle {
        let _ = degrees;
        platform.never()
    }

    /// `SwiftUI.Angle.radians(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "radians(_:)"))]
    pub fn radians_f64(platform: Platform, radians: f64) -> Angle {
        let _ = radians;
        platform.never()
    }
}

impl Angle {
    /// `SwiftUI.Angle.degrees(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "degrees(_:)"))]
    pub fn degrees_f64(platform: Platform, degrees: f64) -> Angle {
        let _ = degrees;
        platform.never()
    }

    /// `SwiftUI.Angle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.Angle.animatableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animatableData"))]
    pub fn animatable_data(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Angle.animatableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animatableData", set))]
    pub fn set_animatable_data(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Angle.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> Angle {
        platform.never()
    }
}

/// `SwiftUI.AngularGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AngularGradient"))]
pub struct AngularGradient {
    pub(crate) absent: Absent,
}

impl Clone for AngularGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.AngularGradient` to `SwiftUI.View`.
impl View for AngularGradient {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}
