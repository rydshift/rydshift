// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiEventEventType {
    /// `UIKit.UIEvent.EventType.touches`.
    pub const TOUCHES: UiEventEventType = UiEventEventType(0);

    /// `UIKit.UIEvent.EventType.motion`.
    pub const MOTION: UiEventEventType = UiEventEventType(1);

    /// `UIKit.UIEvent.EventType.remoteControl`.
    pub const REMOTE_CONTROL: UiEventEventType = UiEventEventType(2);

    /// `UIKit.UIEvent.EventType.presses`.
    pub const PRESSES: UiEventEventType = UiEventEventType(3);

    /// `UIKit.UIEvent.EventType.scroll`.
    pub const SCROLL: UiEventEventType = UiEventEventType(10);

    /// `UIKit.UIEvent.EventType.hover`.
    pub const HOVER: UiEventEventType = UiEventEventType(11);

    /// `UIKit.UIEvent.EventType.transform`.
    pub const TRANSFORM: UiEventEventType = UiEventEventType(14);
}

/// `UIKit.UIFeedbackGenerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFeedbackGenerator", main_actor)
)]
pub struct UiFeedbackGenerator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFeedbackGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFeedbackGenerator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFeedbackGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFeedbackGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFeedbackGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFeedbackGenerator {
    /// `UIKit.UIFeedbackGenerator.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiFeedbackGenerator {
        let _ = view;
        main.never()
    }

    /// `UIKit.UIFeedbackGenerator.prepare()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare()"))]
    pub fn prepare(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFeedbackGenerator.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFeedbackGenerator.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIFeedbackGenerator.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIFieldBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFieldBehavior", main_actor)
)]
pub struct UiFieldBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFieldBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFieldBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFieldBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFieldBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFieldBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFieldBehavior {
    /// `UIKit.UIFieldBehavior.addItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(_:)"))]
    pub fn add_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.removeItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(_:)"))]
    pub fn remove_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.position`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "position"))]
    pub fn position(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.position`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "position", set))]
    pub fn set_position(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region"))]
    pub fn region(&self) -> UiRegion {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region", set))]
    pub fn set_region(&self, value: &UiRegion) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.strength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strength"))]
    pub fn strength(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIFieldBehavior.strength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strength", set))]
    pub fn set_strength(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFieldBehavior.falloff`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "falloff"))]
    pub fn falloff(&self) -> f64 {
        match self.absent {}
    }
}
