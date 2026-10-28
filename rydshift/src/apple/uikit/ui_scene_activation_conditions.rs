// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISceneActivationConditions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneActivationConditions", main_actor)
)]
pub struct UiSceneActivationConditions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneActivationConditions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneActivationConditions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneActivationConditions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneActivationConditions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneActivationConditions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneActivationConditions {
    /// `UIKit.UISceneActivationConditions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneActivationConditions {
        main.never()
    }

    /// `UIKit.UISceneActivationConditions.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        a_decoder: &NsCoder,
    ) -> Option<UiSceneActivationConditions> {
        let _ = a_decoder;
        main.never()
    }

    /// `UIKit.UISceneActivationConditions.canActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canActivateForTargetContentIdentifierPredicate")
    )]
    pub fn can_activate_for_target_content_identifier_predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneActivationConditions.canActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canActivateForTargetContentIdentifierPredicate", set)
    )]
    pub fn set_can_activate_for_target_content_identifier_predicate(&self, value: &NsPredicate) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneActivationConditions.prefersToActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersToActivateForTargetContentIdentifierPredicate")
    )]
    pub fn prefers_to_activate_for_target_content_identifier_predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneActivationConditions.prefersToActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prefersToActivateForTargetContentIdentifierPredicate",
            set
        )
    )]
    pub fn set_prefers_to_activate_for_target_content_identifier_predicate(
        &self,
        value: &NsPredicate,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneActivationConditions.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UISceneActivationConditions.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIScene.ActivationRequestOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.ActivationRequestOptions", main_actor)
)]
pub struct UiSceneActivationRequestOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneActivationRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneActivationRequestOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.ActivationRequestOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneActivationRequestOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneActivationRequestOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneActivationRequestOptions {
    /// `UIKit.UIScene.ActivationRequestOptions.requestingScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestingScene"))]
    pub fn requesting_scene(&self) -> Option<UiScene> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.ActivationRequestOptions.requestingScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestingScene", set))]
    pub fn set_requesting_scene(&self, value: Option<&UiScene>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScene.ActivationRequestOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneActivationRequestOptions {
        main.never()
    }
}

/// `UIKit.UIScene.ActivationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScene.ActivationState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSceneActivationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unattached"))]
    Unattached,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "foregroundActive"))]
    ForegroundActive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "foregroundInactive"))]
    ForegroundInactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "background"))]
    Background,
}

/// `UIKit.UISceneCaptureState`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UISceneCaptureState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSceneCaptureState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
}
