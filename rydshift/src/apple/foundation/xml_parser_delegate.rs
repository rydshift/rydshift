// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.XMLParserDelegate`, which a type conforms to through an adapter: `AnyXmlParserDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.XMLParserDelegate")
)]
pub trait XmlParserDelegate: Sized + 'static {}

/// `Foundation.XMLParser.ErrorCode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.XMLParser.ErrorCode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XmlParserErrorCode(pub isize);

impl XmlParserErrorCode {
    /// `Foundation.XMLParser.ErrorCode.internalError`.
    pub const INTERNAL_ERROR: XmlParserErrorCode = XmlParserErrorCode(1);

    /// `Foundation.XMLParser.ErrorCode.outOfMemoryError`.
    pub const OUT_OF_MEMORY_ERROR: XmlParserErrorCode = XmlParserErrorCode(2);

    /// `Foundation.XMLParser.ErrorCode.documentStartError`.
    pub const DOCUMENT_START_ERROR: XmlParserErrorCode = XmlParserErrorCode(3);

    /// `Foundation.XMLParser.ErrorCode.emptyDocumentError`.
    pub const EMPTY_DOCUMENT_ERROR: XmlParserErrorCode = XmlParserErrorCode(4);

    /// `Foundation.XMLParser.ErrorCode.prematureDocumentEndError`.
    pub const PREMATURE_DOCUMENT_END_ERROR: XmlParserErrorCode = XmlParserErrorCode(5);

    /// `Foundation.XMLParser.ErrorCode.invalidHexCharacterRefError`.
    pub const INVALID_HEX_CHARACTER_REF_ERROR: XmlParserErrorCode = XmlParserErrorCode(6);

    /// `Foundation.XMLParser.ErrorCode.invalidDecimalCharacterRefError`.
    pub const INVALID_DECIMAL_CHARACTER_REF_ERROR: XmlParserErrorCode = XmlParserErrorCode(7);

    /// `Foundation.XMLParser.ErrorCode.invalidCharacterRefError`.
    pub const INVALID_CHARACTER_REF_ERROR: XmlParserErrorCode = XmlParserErrorCode(8);

    /// `Foundation.XMLParser.ErrorCode.invalidCharacterError`.
    pub const INVALID_CHARACTER_ERROR: XmlParserErrorCode = XmlParserErrorCode(9);

    /// `Foundation.XMLParser.ErrorCode.characterRefAtEOFError`.
    pub const CHARACTER_REF_AT_EOF_ERROR: XmlParserErrorCode = XmlParserErrorCode(10);

    /// `Foundation.XMLParser.ErrorCode.characterRefInPrologError`.
    pub const CHARACTER_REF_IN_PROLOG_ERROR: XmlParserErrorCode = XmlParserErrorCode(11);

    /// `Foundation.XMLParser.ErrorCode.characterRefInEpilogError`.
    pub const CHARACTER_REF_IN_EPILOG_ERROR: XmlParserErrorCode = XmlParserErrorCode(12);

    /// `Foundation.XMLParser.ErrorCode.characterRefInDTDError`.
    pub const CHARACTER_REF_IN_DTD_ERROR: XmlParserErrorCode = XmlParserErrorCode(13);

    /// `Foundation.XMLParser.ErrorCode.entityRefAtEOFError`.
    pub const ENTITY_REF_AT_EOF_ERROR: XmlParserErrorCode = XmlParserErrorCode(14);

    /// `Foundation.XMLParser.ErrorCode.entityRefInPrologError`.
    pub const ENTITY_REF_IN_PROLOG_ERROR: XmlParserErrorCode = XmlParserErrorCode(15);

    /// `Foundation.XMLParser.ErrorCode.entityRefInEpilogError`.
    pub const ENTITY_REF_IN_EPILOG_ERROR: XmlParserErrorCode = XmlParserErrorCode(16);

    /// `Foundation.XMLParser.ErrorCode.entityRefInDTDError`.
    pub const ENTITY_REF_IN_DTD_ERROR: XmlParserErrorCode = XmlParserErrorCode(17);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefAtEOFError`.
    pub const PARSED_ENTITY_REF_AT_EOF_ERROR: XmlParserErrorCode = XmlParserErrorCode(18);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefInPrologError`.
    pub const PARSED_ENTITY_REF_IN_PROLOG_ERROR: XmlParserErrorCode = XmlParserErrorCode(19);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefInEpilogError`.
    pub const PARSED_ENTITY_REF_IN_EPILOG_ERROR: XmlParserErrorCode = XmlParserErrorCode(20);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefInInternalSubsetError`.
    pub const PARSED_ENTITY_REF_IN_INTERNAL_SUBSET_ERROR: XmlParserErrorCode =
        XmlParserErrorCode(21);

    /// `Foundation.XMLParser.ErrorCode.entityReferenceWithoutNameError`.
    pub const ENTITY_REFERENCE_WITHOUT_NAME_ERROR: XmlParserErrorCode = XmlParserErrorCode(22);

    /// `Foundation.XMLParser.ErrorCode.entityReferenceMissingSemiError`.
    pub const ENTITY_REFERENCE_MISSING_SEMI_ERROR: XmlParserErrorCode = XmlParserErrorCode(23);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefNoNameError`.
    pub const PARSED_ENTITY_REF_NO_NAME_ERROR: XmlParserErrorCode = XmlParserErrorCode(24);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefMissingSemiError`.
    pub const PARSED_ENTITY_REF_MISSING_SEMI_ERROR: XmlParserErrorCode = XmlParserErrorCode(25);

    /// `Foundation.XMLParser.ErrorCode.undeclaredEntityError`.
    pub const UNDECLARED_ENTITY_ERROR: XmlParserErrorCode = XmlParserErrorCode(26);

    /// `Foundation.XMLParser.ErrorCode.unparsedEntityError`.
    pub const UNPARSED_ENTITY_ERROR: XmlParserErrorCode = XmlParserErrorCode(28);

    /// `Foundation.XMLParser.ErrorCode.entityIsExternalError`.
    pub const ENTITY_IS_EXTERNAL_ERROR: XmlParserErrorCode = XmlParserErrorCode(29);

    /// `Foundation.XMLParser.ErrorCode.entityIsParameterError`.
    pub const ENTITY_IS_PARAMETER_ERROR: XmlParserErrorCode = XmlParserErrorCode(30);

    /// `Foundation.XMLParser.ErrorCode.unknownEncodingError`.
    pub const UNKNOWN_ENCODING_ERROR: XmlParserErrorCode = XmlParserErrorCode(31);

    /// `Foundation.XMLParser.ErrorCode.encodingNotSupportedError`.
    pub const ENCODING_NOT_SUPPORTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(32);

    /// `Foundation.XMLParser.ErrorCode.stringNotStartedError`.
    pub const STRING_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(33);

    /// `Foundation.XMLParser.ErrorCode.stringNotClosedError`.
    pub const STRING_NOT_CLOSED_ERROR: XmlParserErrorCode = XmlParserErrorCode(34);

    /// `Foundation.XMLParser.ErrorCode.namespaceDeclarationError`.
    pub const NAMESPACE_DECLARATION_ERROR: XmlParserErrorCode = XmlParserErrorCode(35);

    /// `Foundation.XMLParser.ErrorCode.entityNotStartedError`.
    pub const ENTITY_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(36);

    /// `Foundation.XMLParser.ErrorCode.entityNotFinishedError`.
    pub const ENTITY_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(37);

    /// `Foundation.XMLParser.ErrorCode.lessThanSymbolInAttributeError`.
    pub const LESS_THAN_SYMBOL_IN_ATTRIBUTE_ERROR: XmlParserErrorCode = XmlParserErrorCode(38);

    /// `Foundation.XMLParser.ErrorCode.attributeNotStartedError`.
    pub const ATTRIBUTE_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(39);

    /// `Foundation.XMLParser.ErrorCode.attributeNotFinishedError`.
    pub const ATTRIBUTE_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(40);

    /// `Foundation.XMLParser.ErrorCode.attributeHasNoValueError`.
    pub const ATTRIBUTE_HAS_NO_VALUE_ERROR: XmlParserErrorCode = XmlParserErrorCode(41);
}
