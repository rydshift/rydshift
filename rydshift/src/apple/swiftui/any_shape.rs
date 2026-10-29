// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.AnyShape`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyShape"))]
pub struct AnyShape {
    pub(crate) absent: Absent,
}

impl Clone for AnyShape {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.AnyShape` to `SwiftUI.View`.
impl View for AnyShape {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl AnyShape {
    /// `SwiftUI.AnyShape.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUI.AnyShape.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}

/// `SwiftUI.AnyShapeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyShapeStyle"))]
pub struct AnyShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AnyShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AnyTransition`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyTransition"))]
pub struct AnyTransition {
    pub(crate) absent: Absent,
}

impl Clone for AnyTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyTransition {
    /// `SwiftUI.AnyTransition.offset(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "offset(_:)"))]
    pub fn offset(platform: Platform, offset: CgSize) -> AnyTransition {
        let _ = offset;
        platform.never()
    }

    /// `SwiftUI.AnyTransition.offset(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "offset(x:y:)"))]
    pub fn offset_x_y(platform: Platform, x: f64, y: f64) -> AnyTransition {
        let _ = (x, y);
        platform.never()
    }

    /// `SwiftUI.AnyTransition.move(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "move(edge:)"))]
    pub fn move_(platform: Platform, edge: Edge) -> AnyTransition {
        let _ = edge;
        platform.never()
    }

    /// `SwiftUI.AnyTransition.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opacity"))]
    pub fn opacity(platform: Platform) -> AnyTransition {
        platform.never()
    }

    /// `SwiftUI.AnyTransition.asymmetric(insertion:removal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "asymmetric(insertion:removal:)")
    )]
    pub fn asymmetric(
        platform: Platform,
        insertion: &AnyTransition,
        removal: &AnyTransition,
    ) -> AnyTransition {
        let _ = (insertion, removal);
        platform.never()
    }

    /// `SwiftUI.AnyTransition.slide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slide"))]
    pub fn slide(platform: Platform) -> AnyTransition {
        platform.never()
    }

    /// `SwiftUI.AnyTransition.push(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "push(from:)"))]
    pub fn push(platform: Platform, edge: Edge) -> AnyTransition {
        let _ = edge;
        platform.never()
    }

    /// `SwiftUI.AnyTransition.animation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animation(_:)"))]
    pub fn animation(&self, animation: Option<&Animation>) -> AnyTransition {
        let _ = animation;
        match self.absent {}
    }

    /// `SwiftUI.AnyTransition.combined(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "combined(with:)"))]
    pub fn combined(&self, other: &AnyTransition) -> AnyTransition {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AnyTransition.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> AnyTransition {
        platform.never()
    }
}

impl AnyTransition {
    /// `SwiftUI.AnyTransition.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scale"))]
    pub fn scale(platform: Platform) -> AnyTransition {
        platform.never()
    }

    /// `SwiftUI.AnyTransition.scale(scale:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "scale(scale:anchor:)"))]
    pub fn scale_scale_anchor(platform: Platform, scale: f64, anchor: &UnitPoint) -> AnyTransition {
        let _ = (scale, anchor);
        platform.never()
    }
}

/// `SwiftUI.AnyView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyView"))]
pub struct AnyView {
    pub(crate) absent: Absent,
}

impl Clone for AnyView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.AnyView` to `SwiftUI.View`.
impl View for AnyView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.App`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.App"))]
pub trait App: Sized {
    /// `SwiftUI.App.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl Scene;

    /// `SwiftUI.App.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
    fn new(main: MainThread) -> Self;

    /// `SwiftUI.App.main()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "main()", main_actor))]
    fn main(main: MainThread) {
        main.never()
    }
}

/// `some SwiftUI.App`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.App"))]
pub struct SomeApp {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.App` to `SwiftUI.App`.
impl App for SomeApp {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = self.absent;
        main.never::<SomeScene>()
    }

    fn new(main: MainThread) -> Self {
        main.never()
    }
}
