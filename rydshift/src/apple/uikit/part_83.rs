// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItemGroup {
    /// `UIKit.UIBarButtonItemGroup.fixedGroup(representativeItem:items:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fixedGroup(representativeItem:items:)")
    )]
    pub fn fixed_group(
        main: MainThread,
        representative_item: Option<&UiBarButtonItem>,
        items: &[&UiBarButtonItem],
    ) -> UiBarButtonItemGroup {
        let _ = (representative_item, items);
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.movableGroup(customizationIdentifier:representativeItem:items:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "movableGroup(customizationIdentifier:representativeItem:items:)"
        )
    )]
    pub fn movable_group(
        main: MainThread,
        customization_identifier: &str,
        representative_item: Option<&UiBarButtonItem>,
        items: &[&UiBarButtonItem],
    ) -> UiBarButtonItemGroup {
        let _ = (customization_identifier, representative_item, items);
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.optionalGroup(customizationIdentifier:isInDefaultCustomization:representativeItem:items:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "optionalGroup(customizationIdentifier:isInDefaultCustomization:representativeItem:items:)"
        )
    )]
    pub fn optional_group(
        main: MainThread,
        customization_identifier: &str,
        is_in_default_customization: bool,
        representative_item: Option<&UiBarButtonItem>,
        items: &[&UiBarButtonItem],
    ) -> UiBarButtonItemGroup {
        let _ = (
            customization_identifier,
            is_in_default_customization,
            representative_item,
            items,
        );
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.init(barButtonItems:representativeItem:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(barButtonItems:representativeItem:)")
    )]
    pub fn with_bar_button_items_representative_item(
        main: MainThread,
        bar_button_items: &[&UiBarButtonItem],
        representative_item: Option<&UiBarButtonItem>,
    ) -> UiBarButtonItemGroup {
        let _ = (bar_button_items, representative_item);
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiBarButtonItemGroup> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.fixedSpace()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "fixedSpace()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn fixed_space(main: MainThread, since: SinceIos26_0Catalyst26_0) -> UiBarButtonItemGroup {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIBarButtonItemGroup.barButtonItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barButtonItems"))]
    pub fn bar_button_items(&self) -> Vec<UiBarButtonItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemGroup.barButtonItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barButtonItems", set))]
    pub fn set_bar_button_items(&self, value: &[&UiBarButtonItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemGroup.representativeItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representativeItem"))]
    pub fn representative_item(&self) -> Option<UiBarButtonItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemGroup.representativeItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representativeItem", set))]
    pub fn set_representative_item(&self, value: Option<&UiBarButtonItem>) {
        let _ = value;
        match self.absent {}
    }
}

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
