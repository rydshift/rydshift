// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPDFTagType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPDFTagType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgpdfTagType(pub i32);

impl CgpdfTagType {
    /// `CoreGraphics.CGPDFTagType.document`.
    pub const DOCUMENT: CgpdfTagType = CgpdfTagType(100);

    /// `CoreGraphics.CGPDFTagType.part`.
    pub const PART: CgpdfTagType = CgpdfTagType(101);

    /// `CoreGraphics.CGPDFTagType.art`.
    pub const ART: CgpdfTagType = CgpdfTagType(102);

    /// `CoreGraphics.CGPDFTagType.section`.
    pub const SECTION: CgpdfTagType = CgpdfTagType(103);

    /// `CoreGraphics.CGPDFTagType.div`.
    pub const DIV: CgpdfTagType = CgpdfTagType(104);

    /// `CoreGraphics.CGPDFTagType.blockQuote`.
    pub const BLOCK_QUOTE: CgpdfTagType = CgpdfTagType(105);

    /// `CoreGraphics.CGPDFTagType.caption`.
    pub const CAPTION: CgpdfTagType = CgpdfTagType(106);

    /// `CoreGraphics.CGPDFTagType.TOC`.
    pub const TOC: CgpdfTagType = CgpdfTagType(107);

    /// `CoreGraphics.CGPDFTagType.TOCI`.
    pub const TOCI: CgpdfTagType = CgpdfTagType(108);

    /// `CoreGraphics.CGPDFTagType.index`.
    pub const INDEX: CgpdfTagType = CgpdfTagType(109);

    /// `CoreGraphics.CGPDFTagType.nonStructure`.
    pub const NON_STRUCTURE: CgpdfTagType = CgpdfTagType(110);

    /// `CoreGraphics.CGPDFTagType.private`.
    pub const PRIVATE: CgpdfTagType = CgpdfTagType(111);

    /// `CoreGraphics.CGPDFTagType.paragraph`.
    pub const PARAGRAPH: CgpdfTagType = CgpdfTagType(200);

    /// `CoreGraphics.CGPDFTagType.header`.
    pub const HEADER: CgpdfTagType = CgpdfTagType(201);

    /// `CoreGraphics.CGPDFTagType.header1`.
    pub const HEADER_1: CgpdfTagType = CgpdfTagType(202);

    /// `CoreGraphics.CGPDFTagType.header2`.
    pub const HEADER_2: CgpdfTagType = CgpdfTagType(203);

    /// `CoreGraphics.CGPDFTagType.header3`.
    pub const HEADER_3: CgpdfTagType = CgpdfTagType(204);

    /// `CoreGraphics.CGPDFTagType.header4`.
    pub const HEADER_4: CgpdfTagType = CgpdfTagType(205);

    /// `CoreGraphics.CGPDFTagType.header5`.
    pub const HEADER_5: CgpdfTagType = CgpdfTagType(206);

    /// `CoreGraphics.CGPDFTagType.header6`.
    pub const HEADER_6: CgpdfTagType = CgpdfTagType(207);

    /// `CoreGraphics.CGPDFTagType.list`.
    pub const LIST: CgpdfTagType = CgpdfTagType(300);

    /// `CoreGraphics.CGPDFTagType.listItem`.
    pub const LIST_ITEM: CgpdfTagType = CgpdfTagType(301);

    /// `CoreGraphics.CGPDFTagType.label`.
    pub const LABEL: CgpdfTagType = CgpdfTagType(302);

    /// `CoreGraphics.CGPDFTagType.listBody`.
    pub const LIST_BODY: CgpdfTagType = CgpdfTagType(303);

    /// `CoreGraphics.CGPDFTagType.table`.
    pub const TABLE: CgpdfTagType = CgpdfTagType(400);

    /// `CoreGraphics.CGPDFTagType.tableRow`.
    pub const TABLE_ROW: CgpdfTagType = CgpdfTagType(401);

    /// `CoreGraphics.CGPDFTagType.tableHeaderCell`.
    pub const TABLE_HEADER_CELL: CgpdfTagType = CgpdfTagType(402);

    /// `CoreGraphics.CGPDFTagType.tableDataCell`.
    pub const TABLE_DATA_CELL: CgpdfTagType = CgpdfTagType(403);

    /// `CoreGraphics.CGPDFTagType.tableHeader`.
    pub const TABLE_HEADER: CgpdfTagType = CgpdfTagType(404);

    /// `CoreGraphics.CGPDFTagType.tableBody`.
    pub const TABLE_BODY: CgpdfTagType = CgpdfTagType(405);

    /// `CoreGraphics.CGPDFTagType.tableFooter`.
    pub const TABLE_FOOTER: CgpdfTagType = CgpdfTagType(406);

    /// `CoreGraphics.CGPDFTagType.span`.
    pub const SPAN: CgpdfTagType = CgpdfTagType(500);

    /// `CoreGraphics.CGPDFTagType.quote`.
    pub const QUOTE: CgpdfTagType = CgpdfTagType(501);

    /// `CoreGraphics.CGPDFTagType.note`.
    pub const NOTE: CgpdfTagType = CgpdfTagType(502);

    /// `CoreGraphics.CGPDFTagType.reference`.
    pub const REFERENCE: CgpdfTagType = CgpdfTagType(503);

    /// `CoreGraphics.CGPDFTagType.bibliography`.
    pub const BIBLIOGRAPHY: CgpdfTagType = CgpdfTagType(504);

    /// `CoreGraphics.CGPDFTagType.code`.
    pub const CODE: CgpdfTagType = CgpdfTagType(505);

    /// `CoreGraphics.CGPDFTagType.link`.
    pub const LINK: CgpdfTagType = CgpdfTagType(506);

    /// `CoreGraphics.CGPDFTagType.annotation`.
    pub const ANNOTATION: CgpdfTagType = CgpdfTagType(507);

    /// `CoreGraphics.CGPDFTagType.ruby`.
    pub const RUBY: CgpdfTagType = CgpdfTagType(600);

    /// `CoreGraphics.CGPDFTagType.rubyBaseText`.
    pub const RUBY_BASE_TEXT: CgpdfTagType = CgpdfTagType(601);

    /// `CoreGraphics.CGPDFTagType.rubyAnnotationText`.
    pub const RUBY_ANNOTATION_TEXT: CgpdfTagType = CgpdfTagType(602);

    /// `CoreGraphics.CGPDFTagType.rubyPunctuation`.
    pub const RUBY_PUNCTUATION: CgpdfTagType = CgpdfTagType(603);

    /// `CoreGraphics.CGPDFTagType.warichu`.
    pub const WARICHU: CgpdfTagType = CgpdfTagType(604);

    /// `CoreGraphics.CGPDFTagType.warichuText`.
    pub const WARICHU_TEXT: CgpdfTagType = CgpdfTagType(605);

    /// `CoreGraphics.CGPDFTagType.warichuPunctiation`.
    pub const WARICHU_PUNCTIATION: CgpdfTagType = CgpdfTagType(606);

    /// `CoreGraphics.CGPDFTagType.figure`.
    pub const FIGURE: CgpdfTagType = CgpdfTagType(700);

    /// `CoreGraphics.CGPDFTagType.formula`.
    pub const FORMULA: CgpdfTagType = CgpdfTagType(701);

    /// `CoreGraphics.CGPDFTagType.form`.
    pub const FORM: CgpdfTagType = CgpdfTagType(702);

    /// `CoreGraphics.CGPDFTagType.object`.
    pub const OBJECT: CgpdfTagType = CgpdfTagType(800);
}

/// `CoreGraphics.CGPSConverter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "CoreGraphics.CGPSConverter",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgpsConverter {
    pub(crate) absent: Absent,
}

impl Clone for CgpsConverter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgpsConverter {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgpsConverter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgpsConverter {
    /// `CoreGraphics.CGPSConverter.abort()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "abort()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn abort(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGPSConverter.isConverting`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isConverting",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_converting(&self) -> bool {
        match self.absent {}
    }
}
