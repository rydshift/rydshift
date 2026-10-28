// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiActionIdentifier {
    /// `UIKit.UIAction.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> UiActionIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIAction.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiActionIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIAction.Identifier.paste`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paste", main_actor))]
    pub fn paste(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.pasteAndMatchStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pasteAndMatchStyle", main_actor)
    )]
    pub fn paste_and_match_style(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.pasteAndGo`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pasteAndGo", main_actor)
    )]
    pub fn paste_and_go(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.pasteAndSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pasteAndSearch", main_actor)
    )]
    pub fn paste_and_search(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.newFromPasteboard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "newFromPasteboard",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn new_from_pasteboard(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiActionIdentifier {
        let _ = since;
        main.never()
    }
}

/// `any UIKit.UIActionSheetDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIActionSheetDelegate", main_actor)
)]
pub struct AnyUiActionSheetDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiActionSheetDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiActionSheetDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiActionSheetDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiActionSheetDelegate {
    /// An object that conforms to `UIKit.UIActionSheetDelegate` by `value`'s impl of `UiActionSheetDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiActionSheetDelegate>(main: MainThread, value: T) -> AnyUiActionSheetDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIActionSheetDelegate`, which a type conforms to through an adapter: `AnyUiActionSheetDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIActionSheetDelegate")
)]
pub trait UiActionSheetDelegate: Sized + 'static {}

/// `UIKit.UIActivity`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIActivity"))]
pub struct UiActivity {
    pub(crate) absent: Absent,
}

impl Clone for UiActivity {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivity {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivity> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivity) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiActivity {
    /// `UIKit.UIActivity.activityCategory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "activityCategory"))]
    pub fn activity_category(platform: Platform) -> UiActivityCategory {
        platform.never()
    }

    /// `UIKit.UIActivity.activityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityType"))]
    pub fn activity_type(&self) -> Option<UiActivityActivityType> {
        match self.absent {}
    }

    /// `UIKit.UIActivity.activityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityTitle"))]
    pub fn activity_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIActivity.activityImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityImage"))]
    pub fn activity_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UIActivity.canPerform(withActivityItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "canPerform(withActivityItems:)")
    )]
    pub fn can_perform(&self, activity_items: &[&NsObject]) -> bool {
        let _ = activity_items;
        match self.absent {}
    }

    /// `UIKit.UIActivity.prepare(withActivityItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(withActivityItems:)"))]
    pub fn prepare(&self, activity_items: &[&NsObject]) {
        let _ = activity_items;
        match self.absent {}
    }

    /// `UIKit.UIActivity.activityViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityViewController"))]
    pub fn activity_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIActivity.perform()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform()"))]
    pub fn perform(&self) {
        match self.absent {}
    }

    /// `UIKit.UIActivity.activityDidFinish(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activityDidFinish(_:)"))]
    pub fn activity_did_finish(&self, completed: bool) {
        let _ = completed;
        match self.absent {}
    }

    /// `UIKit.UIActivity.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiActivity {
        platform.never()
    }
}
