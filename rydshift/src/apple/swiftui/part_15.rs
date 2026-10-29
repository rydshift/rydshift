// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Value> Bindable<Value> {
    /// `SwiftUI.Bindable.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.Bindable.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", set))]
    pub fn set_wrapped_value(&mut self, value: Value)
    where
        Value: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Bindable.projectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "projectedValue"))]
    pub fn projected_value(&self) -> Bindable<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.Binding`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Binding"))]
pub struct Binding<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for Binding<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> Binding<Value> {
    /// `SwiftUI.Binding.transaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transaction"))]
    pub fn transaction(&self) -> Transaction {
        match self.absent {}
    }

    /// Sets `SwiftUI.Binding.transaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transaction", set))]
    pub fn set_transaction(&mut self, value: &Transaction) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Binding.constant(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "constant(_:)"))]
    pub fn constant(platform: Platform, value: Value) -> Binding<Value>
    where
        Value: Copy,
    {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.Binding.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.Binding.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", set))]
    pub fn set_wrapped_value(&self, value: Value)
    where
        Value: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Binding.projectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "projectedValue"))]
    pub fn projected_value(&self) -> Binding<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// `SwiftUI.Binding.init(projectedValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(projectedValue:)"))]
    pub fn with_projected_value(
        platform: Platform,
        projected_value: &Binding<Value>,
    ) -> Binding<Value>
    where
        Value: Copy,
    {
        let _ = projected_value;
        platform.never()
    }

    /// `SwiftUI.Binding.transaction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "transaction(_:)"))]
    pub fn transaction_transaction(&self, transaction: &Transaction) -> Binding<Value>
    where
        Value: Copy,
    {
        let _ = transaction;
        match self.absent {}
    }

    /// `SwiftUI.Binding.animation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animation(_:)"))]
    pub fn animation(&self, animation: Option<&Animation>) -> Binding<Value>
    where
        Value: Copy,
    {
        let _ = animation;
        match self.absent {}
    }
}

/// `SwiftUI.BlendMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.BlendMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BlendMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "multiply"))]
    Multiply,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "screen"))]
    Screen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "darken"))]
    Darken,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lighten"))]
    Lighten,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorDodge"))]
    ColorDodge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorBurn"))]
    ColorBurn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "softLight"))]
    SoftLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hardLight"))]
    HardLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "difference"))]
    Difference,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "exclusion"))]
    Exclusion,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hue"))]
    Hue,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saturation"))]
    Saturation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "color"))]
    Color,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "luminosity"))]
    Luminosity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceAtop"))]
    SourceAtop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationOver"))]
    DestinationOver,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationOut"))]
    DestinationOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plusDarker"))]
    PlusDarker,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plusLighter"))]
    PlusLighter,
}

/// `SwiftUI.BlurReplaceTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BlurReplaceTransition")
)]
pub struct BlurReplaceTransition {
    pub(crate) absent: Absent,
}

impl Clone for BlurReplaceTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BlurReplaceTransition {
    /// `SwiftUI.BlurReplaceTransition.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", main_actor))]
    pub fn configuration(&self, main: MainThread) -> BlurReplaceTransitionConfiguration {
        main.never()
    }

    /// Sets `SwiftUI.BlurReplaceTransition.configuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "configuration", set, main_actor)
    )]
    pub fn set_configuration(
        &mut self,
        main: MainThread,
        value: &BlurReplaceTransitionConfiguration,
    ) {
        let _ = value;
        main.never()
    }

    /// `SwiftUI.BlurReplaceTransition.init(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(configuration:)", main_actor)
    )]
    pub fn with_configuration(
        main: MainThread,
        configuration: &BlurReplaceTransitionConfiguration,
    ) -> BlurReplaceTransition {
        let _ = configuration;
        main.never()
    }

    /// `SwiftUI.BlurReplaceTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<BlurReplaceTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }
}
