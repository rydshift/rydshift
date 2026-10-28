// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPasteboard {
    /// `UIKit.UIPasteboard.general`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "general"))]
    pub fn general(platform: Platform) -> UiPasteboard {
        platform.never()
    }

    /// `UIKit.UIPasteboard.init(name:create:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:create:)"))]
    pub fn with_name_create(
        platform: Platform,
        pasteboard_name: &UiPasteboardName,
        create: bool,
    ) -> Option<UiPasteboard> {
        let _ = (pasteboard_name, create);
        platform.never()
    }

    /// `UIKit.UIPasteboard.withUniqueName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "withUniqueName()"))]
    pub fn with_unique_name(platform: Platform) -> UiPasteboard {
        platform.never()
    }

    /// `UIKit.UIPasteboard.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> UiPasteboardName {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.remove(withName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "remove(withName:)"))]
    pub fn remove(platform: Platform, pasteboard_name: &UiPasteboardName) {
        let _ = pasteboard_name;
        platform.never()
    }

    /// `UIKit.UIPasteboard.isPersistent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPersistent"))]
    pub fn is_persistent(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.changeCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeCount"))]
    pub fn change_count(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.itemProviders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemProviders"))]
    pub fn item_providers(&self) -> Vec<NsItemProvider> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.itemProviders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemProviders", set))]
    pub fn set_item_providers(&self, value: &[&NsItemProvider]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.setItemProviders(_:localOnly:expirationDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setItemProviders(_:localOnly:expirationDate:)")
    )]
    pub fn set_item_providers_local_only_expiration_date(
        &self,
        item_providers: &[&NsItemProvider],
        local_only: bool,
        expiration_date: Option<&Date>,
    ) {
        let _ = (item_providers, local_only, expiration_date);
        match self.absent {}
    }
}

impl UiPasteboard {
    /// `UIKit.UIPasteboard.types`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "types"))]
    pub fn types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.contains(pasteboardTypes:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(pasteboardTypes:)"))]
    pub fn contains_pasteboard_types(&self, pasteboard_types: &[&str]) -> bool {
        let _ = pasteboard_types;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.data(forPasteboardType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forPasteboardType:)"))]
    pub fn data_for_pasteboard_type(&self, pasteboard_type: &str) -> Option<Vec<u8>> {
        let _ = pasteboard_type;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.setValue(_:forPasteboardType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setValue(_:forPasteboardType:)")
    )]
    pub fn set_value(&self, value: &NsObject, pasteboard_type: &str) {
        let _ = (value, pasteboard_type);
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.setData(_:forPasteboardType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setData(_:forPasteboardType:)")
    )]
    pub fn set_data(&self, data: &[u8], pasteboard_type: &str) {
        let _ = (data, pasteboard_type);
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.types(forItemSet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "types(forItemSet:)"))]
    pub fn types_for_item_set(&self, item_set: Option<&IndexSet>) -> Option<Vec<Vec<String>>> {
        let _ = item_set;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.contains(pasteboardTypes:inItemSet:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contains(pasteboardTypes:inItemSet:)")
    )]
    pub fn contains_pasteboard_types_in_item_set(
        &self,
        pasteboard_types: &[&str],
        item_set: Option<&IndexSet>,
    ) -> bool {
        let _ = (pasteboard_types, item_set);
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.itemSet(withPasteboardTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "itemSet(withPasteboardTypes:)")
    )]
    pub fn item_set(&self, pasteboard_types: &[&str]) -> Option<IndexSet> {
        let _ = pasteboard_types;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.data(forPasteboardType:inItemSet:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "data(forPasteboardType:inItemSet:)")
    )]
    pub fn data_for_pasteboard_type_in_item_set(
        &self,
        pasteboard_type: &str,
        item_set: Option<&IndexSet>,
    ) -> Option<Vec<Vec<u8>>> {
        let _ = (pasteboard_type, item_set);
        match self.absent {}
    }
}
