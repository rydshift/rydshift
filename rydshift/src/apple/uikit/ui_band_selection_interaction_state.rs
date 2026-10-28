// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiBarAppearance {
    /// Sets `UIKit.UIBarAppearance.backgroundEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundEffect", set))]
    pub fn set_background_effect(&self, value: Option<&UiBlurEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarAppearance.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage"))]
    pub fn background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarAppearance.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage", set))]
    pub fn set_background_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.backgroundImageContentMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundImageContentMode")
    )]
    pub fn background_image_content_mode(&self) -> UiViewContentMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarAppearance.backgroundImageContentMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundImageContentMode", set)
    )]
    pub fn set_background_image_content_mode(&self, value: UiViewContentMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor"))]
    pub fn shadow_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarAppearance.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor", set))]
    pub fn set_shadow_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.shadowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowImage"))]
    pub fn shadow_image(&self) -> Option<UiImage> {
        match self.absent {}
    }
}

impl UiBarAppearance {
    /// Sets `UIKit.UIBarAppearance.shadowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowImage", set))]
    pub fn set_shadow_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIBarAppearance.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}
