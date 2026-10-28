// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableViewAnimationOptions {
    /// `AppKit.NSTableView.AnimationOptions.effectFade`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "effectFade", main_actor)
    )]
    pub fn effect_fade(main: MainThread) -> NsTableViewAnimationOptions {
        main.never()
    }

    /// `AppKit.NSTableView.AnimationOptions.effectGap`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "effectGap", main_actor)
    )]
    pub fn effect_gap(main: MainThread) -> NsTableViewAnimationOptions {
        main.never()
    }

    /// `AppKit.NSTableView.AnimationOptions.slideUp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideUp", main_actor)
    )]
    pub fn slide_up(main: MainThread) -> NsTableViewAnimationOptions {
        main.never()
    }

    /// `AppKit.NSTableView.AnimationOptions.slideDown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideDown", main_actor)
    )]
    pub fn slide_down(main: MainThread) -> NsTableViewAnimationOptions {
        main.never()
    }

    /// `AppKit.NSTableView.AnimationOptions.slideLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideLeft", main_actor)
    )]
    pub fn slide_left(main: MainThread) -> NsTableViewAnimationOptions {
        main.never()
    }

    /// `AppKit.NSTableView.AnimationOptions.slideRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideRight", main_actor)
    )]
    pub fn slide_right(main: MainThread) -> NsTableViewAnimationOptions {
        main.never()
    }
}

/// `AppKit.NSTableView.ColumnAutoresizingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTableView.ColumnAutoresizingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTableViewColumnAutoresizingStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noColumnAutoresizing"))]
    NoColumnAutoresizing,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "uniformColumnAutoresizingStyle")
    )]
    UniformColumnAutoresizingStyle,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "sequentialColumnAutoresizingStyle")
    )]
    SequentialColumnAutoresizingStyle,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "reverseSequentialColumnAutoresizingStyle")
    )]
    ReverseSequentialColumnAutoresizingStyle,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "lastColumnOnlyAutoresizingStyle")
    )]
    LastColumnOnlyAutoresizingStyle,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "firstColumnOnlyAutoresizingStyle")
    )]
    FirstColumnOnlyAutoresizingStyle,
}

/// `AppKit.NSTableView.DraggingDestinationFeedbackStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTableView.DraggingDestinationFeedbackStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTableViewDraggingDestinationFeedbackStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceList"))]
    SourceList,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gap"))]
    Gap,
}

/// `AppKit.NSTableView.DropOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTableView.DropOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTableViewDropOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "on"))]
    On,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "above"))]
    Above,
}

/// `AppKit.NSTableView.GridLineStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTableView.GridLineStyle")
)]
pub struct NsTableViewGridLineStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsTableViewGridLineStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTableViewGridLineStyle {
    /// `AppKit.NSTableView.GridLineStyle.solidVerticalGridLineMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "solidVerticalGridLineMask", main_actor)
    )]
    pub fn solid_vertical_grid_line_mask(main: MainThread) -> NsTableViewGridLineStyle {
        main.never()
    }

    /// `AppKit.NSTableView.GridLineStyle.solidHorizontalGridLineMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "solidHorizontalGridLineMask", main_actor)
    )]
    pub fn solid_horizontal_grid_line_mask(main: MainThread) -> NsTableViewGridLineStyle {
        main.never()
    }

    /// `AppKit.NSTableView.GridLineStyle.dashedHorizontalGridLineMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dashedHorizontalGridLineMask", main_actor)
    )]
    pub fn dashed_horizontal_grid_line_mask(main: MainThread) -> NsTableViewGridLineStyle {
        main.never()
    }
}

/// `AppKit.NSTableViewRowAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTableViewRowAction"))]
pub struct NsTableViewRowAction {
    pub(crate) absent: Absent,
}

impl Clone for NsTableViewRowAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTableViewRowAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableViewRowAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableViewRowAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableViewRowAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
