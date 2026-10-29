// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Axis`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Axis"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Axis {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `SwiftUI.Axis.Set`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Axis.Set"))]
pub struct AxisSet {
    pub(crate) absent: Absent,
}

impl Clone for AxisSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AxisSet {
    /// `SwiftUI.Axis.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.Axis.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> AxisSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.Axis.Set.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horizontal"))]
    pub fn horizontal(platform: Platform) -> AxisSet {
        platform.never()
    }

    /// `SwiftUI.Axis.Set.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vertical"))]
    pub fn vertical(platform: Platform) -> AxisSet {
        platform.never()
    }
}

/// `SwiftUI.BackgroundProminence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BackgroundProminence")
)]
pub struct BackgroundProminence {
    pub(crate) absent: Absent,
}

impl Clone for BackgroundProminence {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BackgroundProminence {
    /// `SwiftUI.BackgroundProminence.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> BackgroundProminence {
        platform.never()
    }

    /// `SwiftUI.BackgroundProminence.increased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "increased"))]
    pub fn increased(platform: Platform) -> BackgroundProminence {
        platform.never()
    }

    /// `SwiftUI.BackgroundProminence.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.BackgroundStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.BackgroundStyle"))]
pub struct BackgroundStyle {
    pub(crate) absent: Absent,
}

impl Clone for BackgroundStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BackgroundStyle {
    /// `SwiftUI.BackgroundStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BackgroundStyle {
        platform.never()
    }
}

/// `SwiftUI.BackgroundTask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.BackgroundTask"))]
pub struct BackgroundTask<Request, Response> {
    pub(crate) absent: Absent,
    request: PhantomData<Request>,
    response: PhantomData<Response>,
}

impl<Request, Response> Clone for BackgroundTask<Request, Response> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.request, self.response);
        match self.absent {}
    }
}

/// `SwiftUI.BadgeProminence`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.BadgeProminence"))]
pub struct BadgeProminence {
    pub(crate) absent: Absent,
}

impl Clone for BadgeProminence {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BadgeProminence {
    /// `SwiftUI.BadgeProminence.decreased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decreased"))]
    pub fn decreased(platform: Platform) -> BadgeProminence {
        platform.never()
    }

    /// `SwiftUI.BadgeProminence.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> BadgeProminence {
        platform.never()
    }

    /// `SwiftUI.BadgeProminence.increased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "increased"))]
    pub fn increased(platform: Platform) -> BadgeProminence {
        platform.never()
    }

    /// `SwiftUI.BadgeProminence.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.BalancedNavigationSplitViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BalancedNavigationSplitViewStyle")
)]
pub struct BalancedNavigationSplitViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for BalancedNavigationSplitViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BalancedNavigationSplitViewStyle {
    /// `SwiftUI.BalancedNavigationSplitViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> BalancedNavigationSplitViewStyle {
        main.never()
    }

    /// `SwiftUI.BalancedNavigationSplitViewStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &NavigationSplitViewStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Bindable`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Bindable"))]
pub struct Bindable<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for Bindable<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}
