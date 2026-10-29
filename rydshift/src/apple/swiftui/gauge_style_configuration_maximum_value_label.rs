// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.GaugeStyleConfiguration.MaximumValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.MaximumValueLabel")
)]
pub struct GaugeStyleConfigurationMaximumValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationMaximumValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GaugeStyleConfiguration.MaximumValueLabel` to `SwiftUI.View`.
impl View for GaugeStyleConfigurationMaximumValueLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GaugeStyleConfiguration.MinimumValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.MinimumValueLabel")
)]
pub struct GaugeStyleConfigurationMinimumValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationMinimumValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GaugeStyleConfiguration.MinimumValueLabel` to `SwiftUI.View`.
impl View for GaugeStyleConfigurationMinimumValueLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GeometryProxy`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GeometryProxy"))]
pub struct GeometryProxy {
    pub(crate) absent: Absent,
}

impl Clone for GeometryProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GeometryProxy {
    /// `SwiftUI.GeometryProxy.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUI.GeometryProxy.safeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaInsets"))]
    pub fn safe_area_insets(&self) -> EdgeInsets {
        match self.absent {}
    }

    /// `SwiftUI.GeometryProxy.bounds(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bounds(of:)"))]
    pub fn bounds(&self, coordinate_space: &NamedCoordinateSpace) -> Option<CgRect> {
        let _ = coordinate_space;
        match self.absent {}
    }
}

/// `SwiftUI.GeometryReader`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GeometryReader"))]
pub struct GeometryReader<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for GeometryReader<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GeometryReader` to `SwiftUI.View`.
impl<Content: View> View for GeometryReader<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GestureMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GestureMask"))]
pub struct GestureMask {
    pub(crate) absent: Absent,
}

impl Clone for GestureMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GestureMask {
    /// `SwiftUI.GestureMask.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.GestureMask.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GestureMask {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GestureMask.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> GestureMask {
        platform.never()
    }

    /// `SwiftUI.GestureMask.gesture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gesture"))]
    pub fn gesture(platform: Platform) -> GestureMask {
        platform.never()
    }

    /// `SwiftUI.GestureMask.subviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subviews"))]
    pub fn subviews(platform: Platform) -> GestureMask {
        platform.never()
    }

    /// `SwiftUI.GestureMask.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> GestureMask {
        platform.never()
    }
}

/// `SwiftUI.GestureState`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GestureState"))]
pub struct GestureState<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for GestureState<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}
