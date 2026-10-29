// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIActivitySectionTypes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIActivitySectionTypes", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiActivitySectionTypes(pub usize);

impl std::ops::BitOr for UiActivitySectionTypes {
    type Output = UiActivitySectionTypes;

    fn bitor(self, other: UiActivitySectionTypes) -> UiActivitySectionTypes {
        UiActivitySectionTypes(self.0 | other.0)
    }
}

impl UiActivitySectionTypes {
    /// `UIKit.UIActivitySectionTypes.peopleSuggestions`.
    pub const PEOPLE_SUGGESTIONS: UiActivitySectionTypes = UiActivitySectionTypes(1);
}

/// `UIKit.UIActivityViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIActivityViewController", main_actor)
)]
pub struct UiActivityViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiActivityViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiActivityViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivityViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivityViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiActivityViewController {
    /// `UIKit.UIActivityViewController.init(activityItems:applicationActivities:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(activityItems:applicationActivities:)")
    )]
    pub fn with_activity_items_application_activities(
        main: MainThread,
        activity_items: &[&NsObject],
        application_activities: Option<&[&UiActivity]>,
    ) -> UiActivityViewController {
        let _ = (activity_items, application_activities);
        main.never()
    }

    /// `UIKit.UIActivityViewController.excludedActivityTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "excludedActivityTypes"))]
    pub fn excluded_activity_types(&self) -> Option<Vec<UiActivityActivityType>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityViewController.excludedActivityTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "excludedActivityTypes", set)
    )]
    pub fn set_excluded_activity_types(&self, value: Option<&[&UiActivityActivityType]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.excludedActivitySectionTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "excludedActivitySectionTypes")
    )]
    pub fn excluded_activity_section_types(&self) -> UiActivitySectionTypes {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityViewController.excludedActivitySectionTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "excludedActivitySectionTypes", set)
    )]
    pub fn set_excluded_activity_section_types(&self, value: UiActivitySectionTypes) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.allowsProminentActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsProminentActivity"))]
    pub fn allows_prominent_activity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityViewController.allowsProminentActivity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsProminentActivity", set)
    )]
    pub fn set_allows_prominent_activity(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.init(activityItemsConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(activityItemsConfiguration:)")
    )]
    pub fn with_activity_items_configuration(
        main: MainThread,
        activity_items_configuration: &AnyUiActivityItemsConfigurationReading,
    ) -> UiActivityViewController {
        let _ = activity_items_configuration;
        main.never()
    }

    /// `UIKit.UIActivityViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiActivityViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIActivityViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiActivityViewController> {
        let _ = coder;
        main.never()
    }
}

impl UiActivityViewController {
    /// `UIKit.UIActivityViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiActivityViewController {
        main.never()
    }
}

/// `UIKit.UIActivityViewController.CollaborationModeRestriction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIActivityViewController.CollaborationModeRestriction",
        main_actor
    )
)]
pub struct UiActivityViewControllerCollaborationModeRestriction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiActivityViewControllerCollaborationModeRestriction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiActivityViewControllerCollaborationModeRestriction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivityViewController.CollaborationModeRestriction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiActivityViewControllerCollaborationModeRestriction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityViewControllerCollaborationModeRestriction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
