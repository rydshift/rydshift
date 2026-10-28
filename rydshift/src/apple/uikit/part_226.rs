// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.inputUpArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputUpArrow"))]
    pub fn input_up_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputDownArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputDownArrow"))]
    pub fn input_down_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputLeftArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputLeftArrow"))]
    pub fn input_left_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputRightArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputRightArrow"))]
    pub fn input_right_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputEscape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputEscape"))]
    pub fn input_escape(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputPageUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputPageUp"))]
    pub fn input_page_up(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputPageDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputPageDown"))]
    pub fn input_page_down(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputHome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputHome"))]
    pub fn input_home(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputEnd`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputEnd"))]
    pub fn input_end(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f1"))]
    pub fn f1(main: MainThread) -> String {
        main.never()
    }
}

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.f2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f2"))]
    pub fn f2(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f3"))]
    pub fn f3(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f4"))]
    pub fn f4(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f5"))]
    pub fn f5(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f6"))]
    pub fn f6(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f7"))]
    pub fn f7(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f8`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f8"))]
    pub fn f8(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f9`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f9"))]
    pub fn f9(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f10`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f10"))]
    pub fn f10(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f11"))]
    pub fn f11(main: MainThread) -> String {
        main.never()
    }
}

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.f12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f12"))]
    pub fn f12(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputDelete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputDelete"))]
    pub fn input_delete(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiKeyCommand {
        main.never()
    }

    /// `UIKit.UIKeyCommand.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiKeyCommand> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIKeyCommand.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle"))]
    pub fn discoverability_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle", set))]
    pub fn set_discoverability_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
