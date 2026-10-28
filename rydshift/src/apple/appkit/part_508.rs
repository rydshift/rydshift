// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindowController {
    /// `AppKit.NSWindowController.windowTitle(forDocumentDisplayName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowTitle(forDocumentDisplayName:)")
    )]
    pub fn window_title(&self, display_name: &str) -> String {
        let _ = display_name;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.contentViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentViewController"))]
    pub fn content_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowController.contentViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentViewController", set)
    )]
    pub fn set_content_view_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowController.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window", set))]
    pub fn set_window(&self, value: Option<&NsWindow>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.isWindowLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWindowLoaded"))]
    pub fn is_window_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.windowWillLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowWillLoad()"))]
    pub fn window_will_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.windowDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowDidLoad()"))]
    pub fn window_did_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.loadWindow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadWindow()"))]
    pub fn load_window(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }
}

impl NsWindowController {
    /// `AppKit.NSWindowController.showWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showWindow(_:)"))]
    pub fn show_window(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.storyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storyboard"))]
    pub fn storyboard(&self) -> Option<NsStoryboard> {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.dismissController(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissController(_:)"))]
    pub fn dismiss_controller(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsWindowController {
        main.never()
    }

    /// `AppKit.NSWindowController.prepare(for:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(for:sender:)"))]
    pub fn prepare(&self, segue: &NsStoryboardSegue, sender: Option<&NsObject>) {
        let _ = (segue, sender);
        match self.absent {}
    }
}

/// `AppKit.NSWindow.Depth`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.Depth"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowDepth {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "twentyfourBitRGB"))]
    TwentyfourBitRgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sixtyfourBitRGB"))]
    SixtyfourBitRgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onehundredtwentyeightBitRGB"))]
    OnehundredtwentyeightBitRgb,
}

/// `AppKit.NSWindow.Level`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSWindow.Level"))]
pub struct NsWindowLevel {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowLevel {
    /// `AppKit.NSWindow.Level.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSWindow.Level.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSWindow.Level.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.floating`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "floating", main_actor)
    )]
    pub fn floating(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.submenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "submenu", main_actor)
    )]
    pub fn submenu(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.tornOffMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tornOffMenu", main_actor)
    )]
    pub fn torn_off_menu(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.mainMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mainMenu", main_actor)
    )]
    pub fn main_menu(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.statusBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "statusBar", main_actor)
    )]
    pub fn status_bar(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.modalPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "modalPanel", main_actor)
    )]
    pub fn modal_panel(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.popUpMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "popUpMenu", main_actor)
    )]
    pub fn pop_up_menu(main: MainThread) -> NsWindowLevel {
        main.never()
    }
}

impl NsWindowLevel {
    /// `AppKit.NSWindow.Level.screenSaver`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screenSaver", main_actor)
    )]
    pub fn screen_saver(main: MainThread) -> NsWindowLevel {
        main.never()
    }
}

/// `AppKit.NSWindow.NumberListOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWindow.NumberListOptions")
)]
pub struct NsWindowNumberListOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowNumberListOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
