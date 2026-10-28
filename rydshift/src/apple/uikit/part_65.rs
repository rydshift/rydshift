// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `UIKit.UIBarButtonItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBarButtonItem", main_actor)
)]
pub struct UiBarButtonItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarButtonItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarButtonItem {
    /// The value as a `UIKit.UIBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_bar_item(&self) -> UiBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarButtonItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarButtonItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.init(title:image:primaryAction:menu:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:image:primaryAction:menu:)")
    )]
    pub fn with_title_image_primary_action_menu(
        main: MainThread,
        title: Option<&str>,
        image: Option<&UiImage>,
        primary_action: Option<&UiAction>,
        menu: Option<&UiMenu>,
    ) -> UiBarButtonItem {
        let _ = (title, image, primary_action, menu);
        main.never()
    }

    /// `UIKit.UIBarButtonItem.creatingOptionalGroup(customizationIdentifier:isInDefaultCustomization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "creatingOptionalGroup(customizationIdentifier:isInDefaultCustomization:)"
        )
    )]
    pub fn creating_optional_group(
        &self,
        customization_identifier: &str,
        is_in_default_customization: bool,
    ) -> UiBarButtonItemGroup {
        let _ = (customization_identifier, is_in_default_customization);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarButtonItem {
        main.never()
    }

    /// `UIKit.UIBarButtonItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiBarButtonItem> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBarButtonItem.init(customView:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(customView:)"))]
    pub fn with_custom_view(main: MainThread, custom_view: &UiView) -> UiBarButtonItem {
        let _ = custom_view;
        main.never()
    }

    /// `UIKit.UIBarButtonItem.fixedSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fixedSpace(_:)"))]
    pub fn fixed_space_f64(main: MainThread, width: f64) -> UiBarButtonItem {
        let _ = width;
        main.never()
    }

    /// `UIKit.UIBarButtonItem.flexibleSpace()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "flexibleSpace()"))]
    pub fn flexible_space(main: MainThread) -> UiBarButtonItem {
        main.never()
    }

    /// `UIKit.UIBarButtonItem.fixedSpace()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "fixedSpace()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn fixed_space(main: MainThread, since: SinceIos26_0Catalyst26_0) -> UiBarButtonItem {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIBarButtonItem.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width", set))]
    pub fn set_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
