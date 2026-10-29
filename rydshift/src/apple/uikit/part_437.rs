// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextView {
    /// Sets `UIKit.UITextView.pasteDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteDelegate", set))]
    pub fn set_paste_delegate(&self, value: Option<&AnyUiTextPasteDelegate>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITextView.BorderStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextView.BorderStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextViewBorderStyle(pub isize);

impl UiTextViewBorderStyle {
    /// `UIKit.UITextView.BorderStyle.none`.
    pub const NONE: UiTextViewBorderStyle = UiTextViewBorderStyle(0);
}

/// `any UIKit.UITextViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextViewDelegate", main_actor)
)]
pub struct AnyUiTextViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextViewDelegate {
    /// An object that conforms to `UIKit.UITextViewDelegate` by `value`'s impl of `UiTextViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextViewDelegate>(main: MainThread, value: T) -> AnyUiTextViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextViewDelegate`, which a type conforms to through an adapter: `AnyUiTextViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextViewDelegate"))]
pub trait UiTextViewDelegate: Sized + 'static {
    optional_requirement!("scrollViewDidChangeAdjustedContentInset(_:)" fn scroll_view_did_change_adjusted_content_inset(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidEndDecelerating(_:)" fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidEndDragging(_:willDecelerate:)" fn scroll_view_did_end_dragging(&self, main: MainThread, scroll_view: UiScrollView, decelerate: bool));
    optional_requirement!("scrollViewDidEndScrollingAnimation(_:)" fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidScroll(_:)" fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidScrollToTop(_:)" fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidZoom(_:)" fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewShouldScrollToTop(_:)" fn scroll_view_should_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) -> bool);
    optional_requirement!("scrollViewWillBeginDecelerating(_:)" fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewWillBeginDragging(_:)" fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewWillBeginZooming(_:with:)" fn scroll_view_will_begin_zooming(&self, main: MainThread, scroll_view: UiScrollView, view: Option<UiView>));
    optional_requirement!("textViewDidBeginEditing(_:)" fn text_view_did_begin_editing(&self, main: MainThread, text_view: UiTextView));
    optional_requirement!("textViewDidChange(_:)" fn text_view_did_change(&self, main: MainThread, text_view: UiTextView));
    optional_requirement!("textViewDidChangeSelection(_:)" fn text_view_did_change_selection(&self, main: MainThread, text_view: UiTextView));
    optional_requirement!("textViewDidEndEditing(_:)" fn text_view_did_end_editing(&self, main: MainThread, text_view: UiTextView));
    optional_requirement!("textView(_:menuConfigurationFor:defaultMenu:)" fn text_view_menu_configuration_for_default_menu(&self, main: MainThread, text_view: UiTextView, text_item: UiTextItem, default_menu: UiMenu) -> Option<UiTextItemMenuConfiguration>);
    optional_requirement!("textView(_:primaryActionFor:defaultAction:)" fn text_view_primary_action_for_default_action(&self, main: MainThread, text_view: UiTextView, text_item: UiTextItem, default_action: UiAction) -> Option<UiAction>);
    optional_requirement!("textViewShouldBeginEditing(_:)" fn text_view_should_begin_editing(&self, main: MainThread, text_view: UiTextView) -> bool);
    optional_requirement!("textViewShouldEndEditing(_:)" fn text_view_should_end_editing(&self, main: MainThread, text_view: UiTextView) -> bool);
    optional_requirement!("textView(_:textItemMenuWillDisplayFor:animator:)" fn text_view_text_item_menu_will_display_for_animator(&self, main: MainThread, text_view: UiTextView, text_item: UiTextItem, animator: AnyUiContextMenuInteractionAnimating));
    optional_requirement!("textView(_:textItemMenuWillEndFor:animator:)" fn text_view_text_item_menu_will_end_for_animator(&self, main: MainThread, text_view: UiTextView, text_item: UiTextItem, animator: AnyUiContextMenuInteractionAnimating));
    optional_requirement!("textView(_:willDismissEditMenuWith:)" fn text_view_will_dismiss_edit_menu_with(&self, main: MainThread, text_view: UiTextView, animator: AnyUiEditMenuInteractionAnimating));
    optional_requirement!("textView(_:willPresentEditMenuWith:)" fn text_view_will_present_edit_menu_with(&self, main: MainThread, text_view: UiTextView, animator: AnyUiEditMenuInteractionAnimating));
    optional_requirement!("textViewWritingToolsDidEnd(_:)" fn text_view_writing_tools_did_end(&self, main: MainThread, text_view: UiTextView));
    optional_requirement!("textView(_:writingToolsIgnoredRangesInEnclosingRange:)" fn text_view_writing_tools_ignored_ranges_in_enclosing_range(&self, main: MainThread, text_view: UiTextView, enclosing_range: NsRange) -> Vec<NsValue>);
    optional_requirement!("textViewWritingToolsWillBegin(_:)" fn text_view_writing_tools_will_begin(&self, main: MainThread, text_view: UiTextView));
    optional_requirement!("viewForZooming(in:)" fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView>);
}

/// `any UIKit.UITimingCurveProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITimingCurveProvider", main_actor)
)]
pub struct AnyUiTimingCurveProvider {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTimingCurveProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTimingCurveProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTimingCurveProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}
