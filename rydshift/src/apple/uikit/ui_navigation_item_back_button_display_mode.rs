// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINavigationItem.BackButtonDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINavigationItem.BackButtonDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiNavigationItemBackButtonDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "generic"))]
    Generic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minimal"))]
    Minimal,
}

/// `UIKit.UINavigationItem.ItemStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINavigationItem.ItemStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiNavigationItemItemStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "navigator"))]
    Navigator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "browser"))]
    Browser,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "editor"))]
    Editor,
}

/// `UIKit.UINavigationItem.LargeTitleDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINavigationItem.LargeTitleDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiNavigationItemLargeTitleDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inline"))]
    Inline,
}

/// `UIKit.UINib`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UINib", main_actor))]
pub struct UiNib {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNib {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNib {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UINib`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNib> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNib) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiNib {
    /// `UIKit.UINib.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        name: &str,
        bundle_or_nil: Option<&Bundle>,
    ) -> UiNib {
        let _ = (name, bundle_or_nil);
        main.never()
    }

    /// `UIKit.UINib.init(data:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:bundle:)"))]
    pub fn with_data_bundle(
        main: MainThread,
        data: &[u8],
        bundle_or_nil: Option<&Bundle>,
    ) -> UiNib {
        let _ = (data, bundle_or_nil);
        main.never()
    }

    /// `UIKit.UINib.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNib {
        main.never()
    }
}

/// `UIKit.UINib.OptionsKey`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UINib.OptionsKey"))]
pub struct UiNibOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for UiNibOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiNibOptionsKey {
    /// `UIKit.UINib.OptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiNibOptionsKey {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UINib.OptionsKey.externalObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "externalObjects", main_actor)
    )]
    pub fn external_objects(main: MainThread) -> UiNibOptionsKey {
        main.never()
    }
}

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
