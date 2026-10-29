// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.AppStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AppStorage"))]
pub struct AppStorage<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for AppStorage<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> AppStorage<Value> {
    /// `SwiftUI.AppStorage.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.AppStorage.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", set))]
    pub fn set_wrapped_value(&self, value: Value)
    where
        Value: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.AppStorage.projectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "projectedValue"))]
    pub fn projected_value(&self) -> Binding<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.AsyncImage`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AsyncImage"))]
pub struct AsyncImage<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for AsyncImage<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.AsyncImage` to `SwiftUI.View`.
impl<Content: View> View for AsyncImage<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

/// `Foundation.AttributeScopes.SwiftUIAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeScopes.SwiftUIAttributes")
)]
pub struct AttributeScopesSwiftUiAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesSwiftUiAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesSwiftUiAttributes {
    /// `SwiftUI.AttributeScopes.SwiftUIAttributes.foundation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "foundation", module = "SwiftUI")
    )]
    pub fn foundation(&self) -> AttributeScopesFoundationAttributes {
        match self.absent {}
    }
}

/// `SwiftUI.AutomaticControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticControlGroupStyle")
)]
pub struct AutomaticControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticControlGroupStyle {
    /// `SwiftUI.AutomaticControlGroupStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ControlGroupStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AutomaticDisclosureGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticDisclosureGroupStyle")
)]
pub struct AutomaticDisclosureGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticDisclosureGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticDisclosureGroupStyle {
    /// `SwiftUI.AutomaticDisclosureGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AutomaticDisclosureGroupStyle {
        main.never()
    }

    /// `SwiftUI.AutomaticDisclosureGroupStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &DisclosureGroupStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AutomaticFormStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticFormStyle")
)]
pub struct AutomaticFormStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticFormStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticFormStyle {
    /// `SwiftUI.AutomaticFormStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AutomaticFormStyle {
        platform.never()
    }

    /// `SwiftUI.AutomaticFormStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &FormStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AutomaticHoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AutomaticHoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct AutomaticHoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticHoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticHoverEffect {
    /// `SwiftUI.AutomaticHoverEffect.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> AutomaticHoverEffect {
        platform.never()
    }
}
