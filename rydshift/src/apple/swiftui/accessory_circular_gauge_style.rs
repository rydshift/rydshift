// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.AccessoryCircularGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryCircularGaugeStyle")
)]
pub struct AccessoryCircularGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryCircularGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryCircularGaugeStyle {
    /// `SwiftUI.AccessoryCircularGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryCircularGaugeStyle {
        main.never()
    }

    /// `SwiftUI.AccessoryCircularGaugeStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &GaugeStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AccessoryLinearCapacityGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryLinearCapacityGaugeStyle")
)]
pub struct AccessoryLinearCapacityGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryLinearCapacityGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryLinearCapacityGaugeStyle {
    /// `SwiftUI.AccessoryLinearCapacityGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryLinearCapacityGaugeStyle {
        main.never()
    }

    /// `SwiftUI.AccessoryLinearCapacityGaugeStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &GaugeStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AccessoryLinearGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryLinearGaugeStyle")
)]
pub struct AccessoryLinearGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryLinearGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryLinearGaugeStyle {
    /// `SwiftUI.AccessoryLinearGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryLinearGaugeStyle {
        main.never()
    }

    /// `SwiftUI.AccessoryLinearGaugeStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &GaugeStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AdaptableTabBarPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AdaptableTabBarPlacement")
)]
pub struct AdaptableTabBarPlacement {
    pub(crate) absent: Absent,
}

impl Clone for AdaptableTabBarPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AdaptableTabBarPlacement {
    /// `SwiftUI.AdaptableTabBarPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> AdaptableTabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.AdaptableTabBarPlacement.tabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabBar"))]
    pub fn tab_bar(platform: Platform) -> AdaptableTabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.AdaptableTabBarPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.AdaptableTabBarPlacement.sidebar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "sidebar",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn sidebar(platform: Platform) -> AdaptableTabBarPlacement {
        platform.never()
    }
}

/// `SwiftUI.AlertScene`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AlertScene", available = "macOS 15.0")
)]
pub struct AlertScene<Actions: View, Message: View> {
    pub(crate) absent: Absent,
    actions: PhantomData<Actions>,
    message: PhantomData<Message>,
}

impl<Actions: View, Message: View> Clone for AlertScene<Actions, Message> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.actions, self.message);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.AlertScene` to `SwiftUI.Scene`.
impl<Actions: View, Message: View> Scene for AlertScene<Actions, Message> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.actions, self.message);
        main.never::<SomeScene>()
    }
}
