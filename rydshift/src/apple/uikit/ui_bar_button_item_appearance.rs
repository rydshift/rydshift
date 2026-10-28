// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIBarButtonItemAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBarButtonItemAppearance", main_actor)
)]
pub struct UiBarButtonItemAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarButtonItemAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarButtonItemAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarButtonItemAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarButtonItemAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarButtonItemAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiBarButtonItemAppearance {
    /// `UIKit.UIBarButtonItemAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarButtonItemAppearance {
        main.never()
    }

    /// `UIKit.UIBarButtonItemAppearance.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(main: MainThread, style: UiBarButtonItemStyle) -> UiBarButtonItemAppearance {
        let _ = style;
        main.never()
    }

    /// `UIKit.UIBarButtonItemAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiBarButtonItemAppearance {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBarButtonItemAppearance.copy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy()"))]
    pub fn copy(&self) -> UiBarButtonItemAppearance {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemAppearance.configureWithDefault(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "configureWithDefault(for:)"))]
    pub fn configure_with_default(&self, style: UiBarButtonItemStyle) {
        let _ = style;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemAppearance.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "normal"))]
    pub fn normal(&self) -> UiBarButtonItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemAppearance.highlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlighted"))]
    pub fn highlighted(&self) -> UiBarButtonItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemAppearance.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disabled"))]
    pub fn disabled(&self) -> UiBarButtonItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemAppearance.focused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focused"))]
    pub fn focused(&self) -> UiBarButtonItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemAppearance.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl UiBarButtonItemAppearance {
    /// `UIKit.UIBarButtonItemAppearance.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIBarButtonItemGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBarButtonItemGroup", main_actor)
)]
pub struct UiBarButtonItemGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarButtonItemGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarButtonItemGroup {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarButtonItemGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarButtonItemGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarButtonItemGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}
