// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AttributedStringMarkdownSourcePosition {
    /// `Foundation.AttributedString.MarkdownSourcePosition.startLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLine"))]
    pub fn start_line(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownSourcePosition.startColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startColumn"))]
    pub fn start_column(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownSourcePosition.endLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endLine"))]
    pub fn end_line(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownSourcePosition.endColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endColumn"))]
    pub fn end_column(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownSourcePosition.init(startLine:startColumn:endLine:endColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(startLine:startColumn:endLine:endColumn:)")
    )]
    pub fn with_start_line_start_column_end_line_end_column(
        platform: Platform,
        start_line: isize,
        start_column: isize,
        end_line: isize,
        end_column: isize,
    ) -> AttributedStringMarkdownSourcePosition {
        let _ = (start_line, start_column, end_line, end_column);
        platform.never()
    }

    /// `Foundation.AttributedString.MarkdownSourcePosition.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.AttributedString.Runs`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.Runs")
)]
pub struct AttributedStringRuns {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringRuns {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringRuns {
    /// `Foundation.AttributedString.Runs.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> AttributedStringRunsIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> AttributedStringRunsIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: &AttributedStringRunsIndex) -> AttributedStringRunsIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: &AttributedStringRunsIndex) -> AttributedStringRunsIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.distance(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(from:to:)"))]
    pub fn distance(
        &self,
        start: &AttributedStringRunsIndex,
        end: &AttributedStringRunsIndex,
    ) -> isize {
        let _ = (start, end);
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.index(_:offsetBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(_:offsetBy:)"))]
    pub fn index_offset_by(
        &self,
        i: &AttributedStringRunsIndex,
        distance: isize,
    ) -> AttributedStringRunsIndex {
        let _ = (i, distance);
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.index(_:offsetBy:limitedBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "index(_:offsetBy:limitedBy:)")
    )]
    pub fn index_offset_by_limited_by(
        &self,
        i: &AttributedStringRunsIndex,
        distance: isize,
        limit: &AttributedStringRunsIndex,
    ) -> Option<AttributedStringRunsIndex> {
        let _ = (i, distance, limit);
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_attributed_string_runs_index(
        &self,
        position: &AttributedStringRunsIndex,
    ) -> AttributedStringRunsRun {
        let _ = position;
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_attributed_string_index(
        &self,
        position: &AttributedStringIndex,
    ) -> AttributedStringRunsRun {
        let _ = position;
        match self.absent {}
    }
}

/// `Foundation.AttributedString.Runs.Index`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.Runs.Index")
)]
pub struct AttributedStringRunsIndex {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringRunsIndex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.AttributedString.Runs.Run`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.Runs.Run")
)]
pub struct AttributedStringRunsRun {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringRunsRun {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringRunsRun {
    /// `Foundation.AttributedString.Runs.Run.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.AttributedString.Runs.Run.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes"))]
    pub fn attributes(&self) -> AttributeContainer {
        match self.absent {}
    }
}

/// `Foundation.AttributedString.UnicodeScalarView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.UnicodeScalarView")
)]
pub struct AttributedStringUnicodeScalarView {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringUnicodeScalarView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
