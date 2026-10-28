// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTableCellElement {
    /// `HTMLTableCellElement.colSpan`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colSpan"))]
    pub fn col_span(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTableCellElement.colSpan`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "colSpan"))]
    pub fn set_col_span(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.rowSpan`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rowSpan"))]
    pub fn row_span(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTableCellElement.rowSpan`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rowSpan"))]
    pub fn set_row_span(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.headers`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "headers"))]
    pub fn headers(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.headers`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "headers"))]
    pub fn set_headers(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.cellIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cellIndex"))]
    pub fn cell_index(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLTableCellElement.scope`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scope"))]
    pub fn scope(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.scope`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scope"))]
    pub fn set_scope(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.abbr`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "abbr"))]
    pub fn abbr(&self) -> String {
        match self.absent {}
    }
}

impl HtmlTableCellElement {
    /// `HTMLTableCellElement.abbr`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "abbr"))]
    pub fn set_abbr(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.axis`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.axis`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "axis"))]
    pub fn axis(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.axis`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.axis`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "axis"))]
    pub fn set_axis(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.height`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.height`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.width`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.ch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ch"))]
    pub fn ch(&self) -> String {
        match self.absent {}
    }
}
