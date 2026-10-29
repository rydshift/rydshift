// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ViewSpacing {
    /// `SwiftUI.ViewSpacing.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> ViewSpacing {
        platform.never()
    }

    /// `SwiftUI.ViewSpacing.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ViewSpacing {
        platform.never()
    }

    /// `SwiftUI.ViewSpacing.formUnion(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:edges:)"))]
    pub fn form_union(&mut self, other: &ViewSpacing, edges: &EdgeSet) {
        let _ = (other, edges);
        match self.absent {}
    }

    /// `SwiftUI.ViewSpacing.union(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:edges:)"))]
    pub fn union_(&self, other: &ViewSpacing, edges: &EdgeSet) -> ViewSpacing {
        let _ = (other, edges);
        match self.absent {}
    }

    /// `SwiftUI.ViewSpacing.distance(to:along:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:along:)"))]
    pub fn distance(&self, next: &ViewSpacing, axis: Axis) -> f64 {
        let _ = (next, axis);
        match self.absent {}
    }
}

/// `SwiftUI.ViewThatFits`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ViewThatFits"))]
pub struct ViewThatFits<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ViewThatFits<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ViewThatFits` to `SwiftUI.View`.
impl<Content: View> View for ViewThatFits<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> ViewThatFits<Content> {
    /// `SwiftUI.ViewThatFits.init(in:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(in:content:)", builder = "content")
    )]
    pub fn with_in_content(
        platform: Platform,
        axes: &AxisSet,
        content: Content,
    ) -> ViewThatFits<Content> {
        let _ = (axes, content);
        platform.never()
    }
}

/// `SwiftUI.Visibility`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Visibility"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Visibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hidden"))]
    Hidden,
}

/// `SwiftUI.WheelDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WheelDatePickerStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct WheelDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for WheelDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WheelDatePickerStyle {
    /// `SwiftUI.WheelDatePickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init()",
            main_actor,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn new(main: MainThread) -> WheelDatePickerStyle {
        main.never()
    }

    /// `SwiftUI.WheelDatePickerStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "iOS 18.0, macCatalyst 18.0"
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

/// `SwiftUI.WheelPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WheelPickerStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct WheelPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for WheelPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WheelPickerStyle {
    /// `SwiftUI.WheelPickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> WheelPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.Widget`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.Widget"))]
pub trait Widget: Sized {
    /// `SwiftUI.Widget.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl WidgetConfiguration;

    /// `SwiftUI.Widget.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
    fn new(main: MainThread) -> Self;
}

/// `some SwiftUI.Widget`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.Widget"))]
pub struct SomeWidget {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.Widget` to `SwiftUI.Widget`.
impl Widget for SomeWidget {
    fn body(&self, main: MainThread) -> impl WidgetConfiguration {
        let _ = self.absent;
        main.never::<SomeWidgetConfiguration>()
    }

    fn new(main: MainThread) -> Self {
        main.never()
    }
}
