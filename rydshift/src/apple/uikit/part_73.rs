// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItemGroup {
    /// `UIKit.UIBarButtonItemGroup.isDisplayingRepresentativeItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDisplayingRepresentativeItem")
    )]
    pub fn is_displaying_representative_item(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemGroup.alwaysAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alwaysAvailable"))]
    pub fn always_available(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemGroup.alwaysAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alwaysAvailable", set))]
    pub fn set_always_available(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemGroup.menuRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuRepresentation"))]
    pub fn menu_representation(&self) -> Option<UiMenuElement> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemGroup.menuRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuRepresentation", set))]
    pub fn set_menu_representation(&self, value: Option<&UiMenuElement>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemGroup.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemGroup.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarButtonItemGroup {
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIBarButtonItemStateAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBarButtonItemStateAppearance", main_actor)
)]
pub struct UiBarButtonItemStateAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarButtonItemStateAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarButtonItemStateAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarButtonItemStateAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarButtonItemStateAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarButtonItemStateAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiBarButtonItemStateAppearance {
    /// `UIKit.UIBarButtonItemStateAppearance.titlePositionAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePositionAdjustment"))]
    pub fn title_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemStateAppearance.titlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePositionAdjustment", set)
    )]
    pub fn set_title_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemStateAppearance.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage"))]
    pub fn background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemStateAppearance.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage", set))]
    pub fn set_background_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemStateAppearance.backgroundImagePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundImagePositionAdjustment")
    )]
    pub fn background_image_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemStateAppearance.backgroundImagePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundImagePositionAdjustment", set)
    )]
    pub fn set_background_image_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIBarItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIBarItem", main_actor))]
pub struct UiBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
