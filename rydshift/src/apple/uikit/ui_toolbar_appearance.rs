// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIToolbarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIToolbarAppearance", main_actor)
)]
pub struct UiToolbarAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolbarAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolbarAppearance {
    /// The value as a `UIKit.UIBarAppearance`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_bar_appearance(&self) -> UiBarAppearance {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIToolbarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolbarAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolbarAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiToolbarAppearance {
    /// `UIKit.UIToolbarAppearance.buttonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonAppearance"))]
    pub fn button_appearance(&self) -> UiBarButtonItemAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbarAppearance.buttonAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonAppearance", set))]
    pub fn set_button_appearance(&self, value: &UiBarButtonItemAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolbarAppearance.prominentButtonAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prominentButtonAppearance",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn prominent_button_appearance(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiBarButtonItemAppearance {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIToolbarAppearance.prominentButtonAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prominentButtonAppearance",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_prominent_button_appearance(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: &UiBarButtonItemAppearance,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIToolbarAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiToolbarAppearance {
        main.never()
    }

    /// `UIKit.UIToolbarAppearance.init(idiom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(idiom:)"))]
    pub fn with_idiom(main: MainThread, idiom: UiUserInterfaceIdiom) -> UiToolbarAppearance {
        let _ = idiom;
        main.never()
    }

    /// `UIKit.UIToolbarAppearance.init(barAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(barAppearance:)"))]
    pub fn with_bar_appearance(
        main: MainThread,
        bar_appearance: &UiBarAppearance,
    ) -> UiToolbarAppearance {
        let _ = bar_appearance;
        main.never()
    }

    /// `UIKit.UIToolbarAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiToolbarAppearance {
        let _ = coder;
        main.never()
    }
}

/// `any UIKit.UIToolbarDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIToolbarDelegate", main_actor)
)]
pub struct AnyUiToolbarDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiToolbarDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiToolbarDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiToolbarDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiToolbarDelegate {
    /// An object that conforms to `UIKit.UIToolbarDelegate` by `value`'s impl of `UiToolbarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiToolbarDelegate>(main: MainThread, value: T) -> AnyUiToolbarDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIToolbarDelegate`, which a type conforms to through an adapter: `AnyUiToolbarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIToolbarDelegate"))]
pub trait UiToolbarDelegate: Sized + 'static {
    optional_requirement!("position(for:)" fn position(&self, main: MainThread, bar: AnyUiBarPositioning) -> UiBarPosition);
}

/// `UIKit.UITouch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITouch", main_actor))]
pub struct UiTouch {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTouch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTouch {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTouch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTouch) -> bool {
        let _ = other;
        match self.absent {}
    }
}
