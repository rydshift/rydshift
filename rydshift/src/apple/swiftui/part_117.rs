// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SpringLoadingBehavior {
    /// `SwiftUI.SpringLoadingBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SpringLoadingBehavior {
        platform.never()
    }

    /// `SwiftUI.SpringLoadingBehavior.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> SpringLoadingBehavior {
        platform.never()
    }

    /// `SwiftUI.SpringLoadingBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> SpringLoadingBehavior {
        platform.never()
    }

    /// `SwiftUI.SpringLoadingBehavior.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SquareBorderTextFieldStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.SquareBorderTextFieldStyle",
        available = "macOS 15.0"
    )
)]
pub struct SquareBorderTextFieldStyle {
    pub(crate) absent: Absent,
}

impl Clone for SquareBorderTextFieldStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SquareBorderTextFieldStyle {
    /// `SwiftUI.SquareBorderTextFieldStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> SquareBorderTextFieldStyle {
        platform.never()
    }
}

/// `SwiftUI.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.State"))]
pub struct State<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for State<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> State<Value> {
    /// `SwiftUI.State.init(wrappedValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(wrappedValue:)"))]
    pub fn with_wrapped_value(platform: Platform, value: Value) -> State<Value>
    where
        Value: Copy,
    {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.State.init(initialValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(initialValue:)"))]
    pub fn with_initial_value(platform: Platform, value: Value) -> State<Value>
    where
        Value: Copy,
    {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.State.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.State.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", set))]
    pub fn set_wrapped_value(&self, value: Value)
    where
        Value: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.State.projectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "projectedValue"))]
    pub fn projected_value(&self) -> Binding<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.Stepper`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Stepper"))]
pub struct Stepper<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for Stepper<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Stepper` to `SwiftUI.View`.
impl<Label: View> View for Stepper<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.StepperFieldDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.StepperFieldDatePickerStyle",
        available = "macOS 15.0"
    )
)]
pub struct StepperFieldDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for StepperFieldDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StepperFieldDatePickerStyle {
    /// `SwiftUI.StepperFieldDatePickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> StepperFieldDatePickerStyle {
        platform.never()
    }

    /// `SwiftUI.StepperFieldDatePickerStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &DatePickerStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.StrokeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.StrokeStyle"))]
pub struct StrokeStyle {
    pub(crate) absent: Absent,
}

impl Clone for StrokeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
