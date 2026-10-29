// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Value> GestureState<Value> {
    /// `SwiftUI.GestureState.init(wrappedValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(wrappedValue:)"))]
    pub fn with_wrapped_value(platform: Platform, wrapped_value: Value) -> GestureState<Value>
    where
        Value: Copy,
    {
        let _ = wrapped_value;
        platform.never()
    }

    /// `SwiftUI.GestureState.init(initialValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(initialValue:)"))]
    pub fn with_initial_value(platform: Platform, initial_value: Value) -> GestureState<Value>
    where
        Value: Copy,
    {
        let _ = initial_value;
        platform.never()
    }

    /// `SwiftUI.GestureState.init(wrappedValue:resetTransaction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappedValue:resetTransaction:)")
    )]
    pub fn with_wrapped_value_reset_transaction(
        platform: Platform,
        wrapped_value: Value,
        reset_transaction: &Transaction,
    ) -> GestureState<Value>
    where
        Value: Copy,
    {
        let _ = (wrapped_value, reset_transaction);
        platform.never()
    }

    /// `SwiftUI.GestureState.init(initialValue:resetTransaction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(initialValue:resetTransaction:)")
    )]
    pub fn with_initial_value_reset_transaction(
        platform: Platform,
        initial_value: Value,
        reset_transaction: &Transaction,
    ) -> GestureState<Value>
    where
        Value: Copy,
    {
        let _ = (initial_value, reset_transaction);
        platform.never()
    }

    /// `SwiftUI.GestureState.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// `SwiftUI.GestureState.projectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "projectedValue"))]
    pub fn projected_value(&self) -> GestureState<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.GlobalCoordinateSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GlobalCoordinateSpace")
)]
pub struct GlobalCoordinateSpace {
    pub(crate) absent: Absent,
}

impl Clone for GlobalCoordinateSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GlobalCoordinateSpace {
    /// `SwiftUI.GlobalCoordinateSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> GlobalCoordinateSpace {
        platform.never()
    }
}

/// `SwiftUI.Gradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Gradient"))]
pub struct Gradient {
    pub(crate) absent: Absent,
}

impl Clone for Gradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Gradient {
    /// `SwiftUI.Gradient.stops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stops"))]
    pub fn stops(&self) -> Vec<GradientStop> {
        match self.absent {}
    }

    /// Sets `SwiftUI.Gradient.stops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stops", set))]
    pub fn set_stops(&mut self, value: &[&GradientStop]) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Gradient.init(stops:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stops:)"))]
    pub fn with_stops(platform: Platform, stops: &[&GradientStop]) -> Gradient {
        let _ = stops;
        platform.never()
    }

    /// `SwiftUI.Gradient.init(colors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(colors:)"))]
    pub fn with_colors(platform: Platform, colors: &[&Color]) -> Gradient {
        let _ = colors;
        platform.never()
    }

    /// `SwiftUI.Gradient.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.Gradient.colorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorSpace(_:)"))]
    pub fn color_space(&self, space: &GradientColorSpace) -> AnyGradient {
        let _ = space;
        match self.absent {}
    }
}

/// `SwiftUI.Gradient.ColorSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.Gradient.ColorSpace")
)]
pub struct GradientColorSpace {
    pub(crate) absent: Absent,
}

impl Clone for GradientColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GradientColorSpace {
    /// `SwiftUI.Gradient.ColorSpace.device`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "device"))]
    pub fn device(platform: Platform) -> GradientColorSpace {
        platform.never()
    }

    /// `SwiftUI.Gradient.ColorSpace.perceptual`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "perceptual"))]
    pub fn perceptual(platform: Platform) -> GradientColorSpace {
        platform.never()
    }

    /// `SwiftUI.Gradient.ColorSpace.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.Gradient.Stop`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Gradient.Stop"))]
pub struct GradientStop {
    pub(crate) absent: Absent,
}

impl Clone for GradientStop {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
