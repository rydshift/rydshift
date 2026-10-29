// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAlert {
    /// `AppKit.NSAlert.messageText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "messageText"))]
    pub fn message_text(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.messageText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "messageText", set))]
    pub fn set_message_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.informativeText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "informativeText"))]
    pub fn informative_text(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.informativeText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "informativeText", set))]
    pub fn set_informative_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon", set))]
    pub fn set_icon(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.addButton(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addButton(withTitle:)"))]
    pub fn add_button(&self, title: &str) -> NsButton {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSAlert.buttons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttons"))]
    pub fn buttons(&self) -> Vec<NsButton> {
        match self.absent {}
    }

    /// `AppKit.NSAlert.alertStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertStyle"))]
    pub fn alert_style(&self) -> NsAlertStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.alertStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertStyle", set))]
    pub fn set_alert_style(&self, value: NsAlertStyle) {
        let _ = value;
        match self.absent {}
    }
}

impl NsAlert {
    /// `AppKit.NSAlert.showsHelp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsHelp"))]
    pub fn shows_help(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.showsHelp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsHelp", set))]
    pub fn set_shows_help(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsAlertDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsAlertDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.layout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layout()"))]
    pub fn layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSAlert.runModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal()"))]
    pub fn run_modal(&self) -> NsApplicationModalResponse {
        match self.absent {}
    }

    /// `AppKit.NSAlert.showsSuppressionButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSuppressionButton"))]
    pub fn shows_suppression_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.showsSuppressionButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSuppressionButton", set)
    )]
    pub fn set_shows_suppression_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsAlert {
    /// `AppKit.NSAlert.suppressionButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "suppressionButton"))]
    pub fn suppression_button(&self) -> Option<NsButton> {
        match self.absent {}
    }

    /// `AppKit.NSAlert.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> NsWindow {
        match self.absent {}
    }

    /// `AppKit.NSAlert.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsAlert {
        main.never()
    }
}

/// `any AppKit.NSAlertDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSAlertDelegate"))]
pub struct AnyNsAlertDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAlertDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAlertDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAlertDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsAlertDelegate {
    /// An object that conforms to `AppKit.NSAlertDelegate` by `value`'s impl of `NsAlertDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsAlertDelegate>(main: MainThread, value: T) -> AnyNsAlertDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSAlertDelegate`, which a type conforms to through an adapter: `AnyNsAlertDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSAlertDelegate"))]
pub trait NsAlertDelegate: Sized + 'static {
    /// `AppKit.NSAlertDelegate.alertShowHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "alertShowHelp(_:)"))]
    fn alert_show_help(&self, main: MainThread, alert: NsAlert) -> bool {
        let _ = alert;
        main.never()
    }
}

/// `AppKit.NSAlert.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSAlert.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAlertStyle(pub usize);
