// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsText {
    /// Sets `AppKit.NSText.isVerticallyResizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isVerticallyResizable", set)
    )]
    pub fn set_is_vertically_resizable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSText.copy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy(_:)"))]
    pub fn copy(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.copyFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copyFont(_:)"))]
    pub fn copy_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.copyRuler(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copyRuler(_:)"))]
    pub fn copy_ruler(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.cut(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cut(_:)"))]
    pub fn cut(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.delete(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "delete(_:)"))]
    pub fn delete(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.paste(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "paste(_:)"))]
    pub fn paste(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.pasteFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteFont(_:)"))]
    pub fn paste_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.pasteRuler(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteRuler(_:)"))]
    pub fn paste_ruler(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.changeFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeFont(_:)"))]
    pub fn change_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignLeft(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignLeft(_:)"))]
    pub fn align_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignRight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignRight(_:)"))]
    pub fn align_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignCenter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignCenter(_:)"))]
    pub fn align_center(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subscript(_:)"))]
    pub fn subscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.superscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "superscript(_:)"))]
    pub fn superscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.underline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:)"))]
    pub fn underline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.unscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unscript(_:)"))]
    pub fn unscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.showGuessPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showGuessPanel(_:)"))]
    pub fn show_guess_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.checkSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkSpelling(_:)"))]
    pub fn check_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.toggleRuler(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleRuler(_:)"))]
    pub fn toggle_ruler(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.didBeginEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBeginEditingNotification")
    )]
    pub fn did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSText.didEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndEditingNotification")
    )]
    pub fn did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSText.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSText.movementUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "movementUserInfoKey")
    )]
    pub fn movement_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSText.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsText {
        main.never()
    }

    /// `AppKit.NSText.changeSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeSpelling(_:)"))]
    pub fn change_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.ignoreSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoreSpelling(_:)"))]
    pub fn ignore_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

/// `AppKit.NSTextAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTextAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextAlignment(pub isize);
