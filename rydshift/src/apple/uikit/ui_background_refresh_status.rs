// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIBackgroundRefreshStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIBackgroundRefreshStatus")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBackgroundRefreshStatus(pub isize);

impl UiBackgroundRefreshStatus {
    /// `UIKit.UIBackgroundRefreshStatus.restricted`.
    pub const RESTRICTED: UiBackgroundRefreshStatus = UiBackgroundRefreshStatus(0);

    /// `UIKit.UIBackgroundRefreshStatus.denied`.
    pub const DENIED: UiBackgroundRefreshStatus = UiBackgroundRefreshStatus(1);

    /// `UIKit.UIBackgroundRefreshStatus.available`.
    pub const AVAILABLE: UiBackgroundRefreshStatus = UiBackgroundRefreshStatus(2);
}

/// `UIKit.UIBackgroundTaskIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIBackgroundTaskIdentifier")
)]
pub struct UiBackgroundTaskIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiBackgroundTaskIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiBackgroundTaskIdentifier {
    /// `UIKit.UIBackgroundTaskIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UiBackgroundTaskIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIBackgroundTaskIdentifier.invalid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invalid"))]
    pub fn invalid(platform: Platform) -> UiBackgroundTaskIdentifier {
        platform.never()
    }
}

/// `UIKit.UIBandSelectionInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBandSelectionInteraction", main_actor)
)]
pub struct UiBandSelectionInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBandSelectionInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBandSelectionInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBandSelectionInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBandSelectionInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBandSelectionInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiBandSelectionInteraction {
    /// `UIKit.UIBandSelectionInteraction.selectionRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionRect"))]
    pub fn selection_rect(&self) -> Option<CgRect> {
        match self.absent {}
    }

    /// `UIKit.UIBandSelectionInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBandSelectionInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBandSelectionInteraction.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiBandSelectionInteractionState {
        match self.absent {}
    }

    /// `UIKit.UIBandSelectionInteraction.initialModifierFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "initialModifierFlags"))]
    pub fn initial_modifier_flags(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIBandSelectionInteraction.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", callback = "main"))]
    pub fn new_box_dyn_fn_mut_ui_band_selection_interaction(
        main: MainThread,
        selection_handler: Box<dyn FnMut(UiBandSelectionInteraction)>,
    ) -> UiBandSelectionInteraction {
        let _ = selection_handler;
        main.never()
    }

    /// `UIKit.UIBandSelectionInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBandSelectionInteraction {
        main.never()
    }

    /// `UIKit.UIBandSelectionInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIBandSelectionInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIBandSelectionInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIBandSelectionInteraction.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIBandSelectionInteraction.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBandSelectionInteractionState(pub isize);

impl UiBandSelectionInteractionState {
    /// `UIKit.UIBandSelectionInteraction.State.possible`.
    pub const POSSIBLE: UiBandSelectionInteractionState = UiBandSelectionInteractionState(0);

    /// `UIKit.UIBandSelectionInteraction.State.began`.
    pub const BEGAN: UiBandSelectionInteractionState = UiBandSelectionInteractionState(1);

    /// `UIKit.UIBandSelectionInteraction.State.selecting`.
    pub const SELECTING: UiBandSelectionInteractionState = UiBandSelectionInteractionState(2);

    /// `UIKit.UIBandSelectionInteraction.State.ended`.
    pub const ENDED: UiBandSelectionInteractionState = UiBandSelectionInteractionState(3);
}

/// `UIKit.UIBarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBarAppearance", main_actor)
)]
pub struct UiBarAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}
