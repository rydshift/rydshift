// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiBarItem {
    /// `UIKit.UIBarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarItem {
        main.never()
    }

    /// `UIKit.UIBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiBarItem> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.landscapeImagePhone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "landscapeImagePhone"))]
    pub fn landscape_image_phone(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.landscapeImagePhone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "landscapeImagePhone", set))]
    pub fn set_landscape_image_phone(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBarItem {
    /// `UIKit.UIBarItem.largeContentSizeImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentSizeImage"))]
    pub fn large_content_size_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.largeContentSizeImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentSizeImage", set)
    )]
    pub fn set_large_content_size_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.imageInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageInsets"))]
    pub fn image_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.imageInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageInsets", set))]
    pub fn set_image_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.landscapeImagePhoneInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "landscapeImagePhoneInsets"))]
    pub fn landscape_image_phone_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.landscapeImagePhoneInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "landscapeImagePhoneInsets", set)
    )]
    pub fn set_landscape_image_phone_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.largeContentSizeImageInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentSizeImageInsets")
    )]
    pub fn large_content_size_image_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.largeContentSizeImageInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentSizeImageInsets", set)
    )]
    pub fn set_large_content_size_image_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}
