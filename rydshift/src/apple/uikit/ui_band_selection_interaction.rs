// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    pub fn new(
        main: MainThread,
        selection_handler: Box<dyn FnMut(UiBandSelectionInteraction)>,
    ) -> UiBandSelectionInteraction {
        let _ = selection_handler;
        main.never()
    }
}

/// `UIKit.UIBandSelectionInteraction.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIBandSelectionInteraction.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBandSelectionInteractionState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "possible"))]
    Possible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "began"))]
    Began,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selecting"))]
    Selecting,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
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

impl UiBarAppearance {
    /// `UIKit.UIBarAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarAppearance {
        main.never()
    }

    /// `UIKit.UIBarAppearance.init(idiom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(idiom:)"))]
    pub fn with_idiom(main: MainThread, idiom: UiUserInterfaceIdiom) -> UiBarAppearance {
        let _ = idiom;
        main.never()
    }

    /// `UIKit.UIBarAppearance.idiom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "idiom"))]
    pub fn idiom(&self) -> UiUserInterfaceIdiom {
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.init(barAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(barAppearance:)"))]
    pub fn with_bar_appearance(
        main: MainThread,
        bar_appearance: &UiBarAppearance,
    ) -> UiBarAppearance {
        let _ = bar_appearance;
        main.never()
    }

    /// `UIKit.UIBarAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiBarAppearance {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBarAppearance.copy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy()"))]
    pub fn copy(&self) -> UiBarAppearance {
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.configureWithDefaultBackground()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "configureWithDefaultBackground()")
    )]
    pub fn configure_with_default_background(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.configureWithOpaqueBackground()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "configureWithOpaqueBackground()")
    )]
    pub fn configure_with_opaque_background(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.configureWithTransparentBackground()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "configureWithTransparentBackground()")
    )]
    pub fn configure_with_transparent_background(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.backgroundEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundEffect"))]
    pub fn background_effect(&self) -> Option<UiBlurEffect> {
        match self.absent {}
    }
}
