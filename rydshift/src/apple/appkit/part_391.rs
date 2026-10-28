// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.textView(_:candidates:forSelectedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:candidates:forSelectedRange:)")
    )]
    pub fn text_view_candidates_for_selected_range(
        &self,
        text_view: &NsTextView,
        candidates: &[&NsTextCheckingResult],
        selected_range: NsRange,
    ) -> Vec<NsTextCheckingResult> {
        let _ = (text_view, candidates, selected_range);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:shouldSelectCandidateAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:shouldSelectCandidateAt:)")
    )]
    pub fn text_view_should_select_candidate_at(
        &self,
        text_view: &NsTextView,
        index: isize,
    ) -> bool {
        let _ = (text_view, index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textViewWritingToolsWillBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textViewWritingToolsWillBegin(_:)")
    )]
    pub fn text_view_writing_tools_will_begin(&self, text_view: &NsTextView) {
        let _ = text_view;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textViewWritingToolsDidEnd(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textViewWritingToolsDidEnd(_:)")
    )]
    pub fn text_view_writing_tools_did_end(&self, text_view: &NsTextView) {
        let _ = text_view;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:writingToolsIgnoredRangesInEnclosingRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:writingToolsIgnoredRangesInEnclosingRange:)")
    )]
    pub fn text_view_writing_tools_ignored_ranges_in_enclosing_range(
        &self,
        text_view: &NsTextView,
        enclosing_range: NsRange,
    ) -> Vec<NsValue> {
        let _ = (text_view, enclosing_range);
        match self.absent {}
    }
}

/// `AppKit.NSTableView.AnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTableView.AnimationOptions")
)]
pub struct NsTableViewAnimationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTableViewAnimationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
