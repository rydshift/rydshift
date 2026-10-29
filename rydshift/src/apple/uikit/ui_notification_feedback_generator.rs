// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINotificationFeedbackGenerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINotificationFeedbackGenerator", main_actor)
)]
pub struct UiNotificationFeedbackGenerator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNotificationFeedbackGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNotificationFeedbackGenerator {
    /// The value as a `UIKit.UIFeedbackGenerator`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_feedback_generator(&self) -> UiFeedbackGenerator {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UINotificationFeedbackGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNotificationFeedbackGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNotificationFeedbackGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiNotificationFeedbackGenerator {
    /// `UIKit.UINotificationFeedbackGenerator.notificationOccurred(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "notificationOccurred(_:)"))]
    pub fn notification_occurred(
        &self,
        notification_type: UiNotificationFeedbackGeneratorFeedbackType,
    ) {
        let _ = notification_type;
        match self.absent {}
    }

    /// `UIKit.UINotificationFeedbackGenerator.notificationOccurred(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "notificationOccurred(_:at:)"))]
    pub fn notification_occurred_at(
        &self,
        notification_type: UiNotificationFeedbackGeneratorFeedbackType,
        location: CgPoint,
    ) {
        let _ = (notification_type, location);
        match self.absent {}
    }

    /// `UIKit.UINotificationFeedbackGenerator.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiNotificationFeedbackGenerator {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UINotificationFeedbackGenerator.FeedbackType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINotificationFeedbackGenerator.FeedbackType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNotificationFeedbackGeneratorFeedbackType(pub isize);

impl UiNotificationFeedbackGeneratorFeedbackType {
    /// `UIKit.UINotificationFeedbackGenerator.FeedbackType.success`.
    pub const SUCCESS: UiNotificationFeedbackGeneratorFeedbackType =
        UiNotificationFeedbackGeneratorFeedbackType(0);

    /// `UIKit.UINotificationFeedbackGenerator.FeedbackType.warning`.
    pub const WARNING: UiNotificationFeedbackGeneratorFeedbackType =
        UiNotificationFeedbackGeneratorFeedbackType(1);

    /// `UIKit.UINotificationFeedbackGenerator.FeedbackType.error`.
    pub const ERROR: UiNotificationFeedbackGeneratorFeedbackType =
        UiNotificationFeedbackGeneratorFeedbackType(2);
}

/// `any UIKit.UIObjectRestoration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIObjectRestoration", main_actor)
)]
pub struct AnyUiObjectRestoration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiObjectRestoration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiObjectRestoration {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiObjectRestoration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIOffset`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "UIKit.UIOffset"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UiOffset {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "horizontal"))]
    pub horizontal: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "vertical"))]
    pub vertical: f64,
}

impl UiOffset {
    /// `UIKit.UIOffset.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiOffset {
        platform.never()
    }

    /// `UIKit.UIOffset.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiOffset {
        platform.never()
    }
}

/// `UIKit.UIOpenURLContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIOpenURLContext", main_actor)
)]
pub struct UiOpenUrlContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiOpenUrlContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiOpenUrlContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIOpenURLContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiOpenUrlContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiOpenUrlContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiOpenUrlContext {
    /// `UIKit.UIOpenURLContext.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIOpenURLContext.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> UiSceneOpenUrlOptions {
        match self.absent {}
    }
}
