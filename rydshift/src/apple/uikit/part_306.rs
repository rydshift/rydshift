// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.pasteAndMatchStyle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteAndMatchStyle(_:)"))]
    pub fn paste_and_match_style(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.pasteAndGo(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteAndGo(_:)"))]
    pub fn paste_and_go(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.pasteAndSearch(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteAndSearch(_:)"))]
    pub fn paste_and_search(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.newFromPasteboard(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "newFromPasteboard(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn new_from_pasteboard(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.select(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "select(_:)"))]
    pub fn select(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.delete(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "delete(_:)"))]
    pub fn delete(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.makeTextWritingDirectionLeftToRight(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeTextWritingDirectionLeftToRight(_:)")
    )]
    pub fn make_text_writing_direction_left_to_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.makeTextWritingDirectionRightToLeft(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeTextWritingDirectionRightToLeft(_:)")
    )]
    pub fn make_text_writing_direction_right_to_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.toggleBoldface(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleBoldface(_:)"))]
    pub fn toggle_boldface(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl UiResponder {
    /// `UIKit.UIResponder.toggleItalics(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleItalics(_:)"))]
    pub fn toggle_italics(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.toggleUnderline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleUnderline(_:)"))]
    pub fn toggle_underline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.increaseSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "increaseSize(_:)"))]
    pub fn increase_size(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.decreaseSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decreaseSize(_:)"))]
    pub fn decrease_size(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.alignLeft(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "alignLeft(_:)", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn align_left(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.alignCenter(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "alignCenter(_:)", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn align_center(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.alignJustified(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "alignJustified(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn align_justified(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.alignRight(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "alignRight(_:)", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn align_right(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.find(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "find(_:)"))]
    pub fn find(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.findAndReplace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findAndReplace(_:)"))]
    pub fn find_and_replace(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}
