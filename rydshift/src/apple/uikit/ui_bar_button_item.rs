// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView"))]
    pub fn custom_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView", set))]
    pub fn set_custom_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction"))]
    pub fn primary_action(&self) -> Option<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction", set))]
    pub fn set_primary_action(&self, value: Option<&UiAction>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<UiMenu> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&UiMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.preferredMenuElementOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMenuElementOrder"))]
    pub fn preferred_menu_element_order(&self) -> UiContextMenuConfigurationElementOrder {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.preferredMenuElementOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredMenuElementOrder", set)
    )]
    pub fn set_preferred_menu_element_order(&self, value: UiContextMenuConfigurationElementOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.changesSelectionAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "changesSelectionAsPrimaryAction")
    )]
    pub fn changes_selection_as_primary_action(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.changesSelectionAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "changesSelectionAsPrimaryAction", set)
    )]
    pub fn set_changes_selection_as_primary_action(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
