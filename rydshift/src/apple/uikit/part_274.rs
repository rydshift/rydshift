// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPasteboard {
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

    /// `UIKit.UIPasteboard.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string", set))]
    pub fn set_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.strings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strings"))]
    pub fn strings(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.strings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strings", set))]
    pub fn set_strings(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.urls`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urls"))]
    pub fn urls(&self) -> Option<Vec<Url>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.urls`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urls", set))]
    pub fn set_urls(&self, value: Option<&[&Url]>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPasteboard {
    /// `UIKit.UIPasteboard.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.images`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "images"))]
    pub fn images(&self) -> Option<Vec<UiImage>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.images`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "images", set))]
    pub fn set_images(&self, value: Option<&[&UiImage]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.colors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colors"))]
    pub fn colors(&self) -> Option<Vec<UiColor>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteboard.colors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colors", set))]
    pub fn set_colors(&self, value: Option<&[&UiColor]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.hasStrings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasStrings"))]
    pub fn has_strings(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.hasURLs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasURLs"))]
    pub fn has_ur_ls(&self) -> bool {
        match self.absent {}
    }
}

impl UiPasteboard {
    /// `UIKit.UIPasteboard.hasImages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasImages"))]
    pub fn has_images(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.hasColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasColors"))]
    pub fn has_colors(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.changedNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changedNotification")
    )]
    pub fn changed_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIPasteboard.changedTypesAddedUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changedTypesAddedUserInfoKey")
    )]
    pub fn changed_types_added_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIPasteboard.changedTypesRemovedUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changedTypesRemovedUserInfoKey")
    )]
    pub fn changed_types_removed_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIPasteboard.removedNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "removedNotification")
    )]
    pub fn removed_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIPasteboard.typeListString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListString"))]
    pub fn type_list_string(platform: Platform) -> NsArray {
        platform.never()
    }

    /// Sets `UIKit.UIPasteboard.typeListString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "typeListString", set)
    )]
    pub fn set_type_list_string(platform: Platform, value: &NsArray) {
        let _ = value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.typeListURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListURL"))]
    pub fn type_list_url(platform: Platform) -> NsArray {
        platform.never()
    }

    /// Sets `UIKit.UIPasteboard.typeListURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListURL", set))]
    pub fn set_type_list_url(platform: Platform, value: &NsArray) {
        let _ = value;
        platform.never()
    }
}
