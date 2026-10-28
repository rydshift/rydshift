// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextView {
    /// `UIKit.UITextView.position(from:in:offset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "position(from:in:offset:)"))]
    pub fn position_from_in_offset(
        &self,
        position: &UiTextPosition,
        direction: UiTextLayoutDirection,
        offset: isize,
    ) -> Option<UiTextPosition> {
        let _ = (position, direction, offset);
        match self.absent {}
    }

    /// `UIKit.UITextView.compare(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:to:)"))]
    pub fn compare(&self, position: &UiTextPosition, other: &UiTextPosition) -> ComparisonResult {
        let _ = (position, other);
        match self.absent {}
    }

    /// `UIKit.UITextView.offset(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(from:to:)"))]
    pub fn offset(&self, from: &UiTextPosition, to_position: &UiTextPosition) -> isize {
        let _ = (from, to_position);
        match self.absent {}
    }

    /// `UIKit.UITextView.inputDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputDelegate"))]
    pub fn input_delegate(&self) -> Option<AnyUiTextInputDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.inputDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputDelegate", set))]
    pub fn set_input_delegate(&self, value: Option<&AnyUiTextInputDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.tokenizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenizer"))]
    pub fn tokenizer(&self) -> AnyUiTextInputTokenizer {
        match self.absent {}
    }

    /// `UIKit.UITextView.position(within:farthestIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "position(within:farthestIn:)")
    )]
    pub fn position_within_farthest_in(
        &self,
        range: &UiTextRange,
        direction: UiTextLayoutDirection,
    ) -> Option<UiTextPosition> {
        let _ = (range, direction);
        match self.absent {}
    }

    /// `UIKit.UITextView.characterRange(byExtending:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "characterRange(byExtending:in:)")
    )]
    pub fn character_range_by_extending_in(
        &self,
        position: &UiTextPosition,
        direction: UiTextLayoutDirection,
    ) -> Option<UiTextRange> {
        let _ = (position, direction);
        match self.absent {}
    }

    /// `UIKit.UITextView.baseWritingDirection(for:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "baseWritingDirection(for:in:)")
    )]
    pub fn base_writing_direction(
        &self,
        position: &UiTextPosition,
        direction: UiTextStorageDirection,
    ) -> NsWritingDirection {
        let _ = (position, direction);
        match self.absent {}
    }

    /// `UIKit.UITextView.setBaseWritingDirection(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBaseWritingDirection(_:for:)")
    )]
    pub fn set_base_writing_direction(
        &self,
        writing_direction: NsWritingDirection,
        range: &UiTextRange,
    ) {
        let _ = (writing_direction, range);
        match self.absent {}
    }
}

impl UiTextView {
    /// `UIKit.UITextView.firstRect(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "firstRect(for:)"))]
    pub fn first_rect(&self, range: &UiTextRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextView.caretRect(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caretRect(for:)"))]
    pub fn caret_rect(&self, position: &UiTextPosition) -> CgRect {
        let _ = position;
        match self.absent {}
    }

    /// `UIKit.UITextView.selectionRects(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionRects(for:)"))]
    pub fn selection_rects(&self, range: &UiTextRange) -> Vec<UiTextSelectionRect> {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextView.closestPosition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closestPosition(to:)"))]
    pub fn closest_position_to(&self, point: CgPoint) -> Option<UiTextPosition> {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextView.closestPosition(to:within:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closestPosition(to:within:)"))]
    pub fn closest_position_to_within(
        &self,
        point: CgPoint,
        range: &UiTextRange,
    ) -> Option<UiTextPosition> {
        let _ = (point, range);
        match self.absent {}
    }

    /// `UIKit.UITextView.characterRange(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterRange(at:)"))]
    pub fn character_range_at(&self, point: CgPoint) -> Option<UiTextRange> {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextView.shouldChangeText(in:replacementText:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldChangeText(in:replacementText:)")
    )]
    pub fn should_change_text(&self, range: &UiTextRange, text: &str) -> bool {
        let _ = (range, text);
        match self.absent {}
    }

    /// `UIKit.UITextView.position(within:atCharacterOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "position(within:atCharacterOffset:)")
    )]
    pub fn position_within_at_character_offset(
        &self,
        range: &UiTextRange,
        offset: isize,
    ) -> Option<UiTextPosition> {
        let _ = (range, offset);
        match self.absent {}
    }

    /// `UIKit.UITextView.characterOffset(of:within:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterOffset(of:within:)"))]
    pub fn character_offset(&self, position: &UiTextPosition, range: &UiTextRange) -> isize {
        let _ = (position, range);
        match self.absent {}
    }

    /// `UIKit.UITextView.textInputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textInputView"))]
    pub fn text_input_view(&self) -> UiView {
        match self.absent {}
    }
}
