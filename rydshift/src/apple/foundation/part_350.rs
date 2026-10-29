// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl XmlParserErrorCode {
    /// `Foundation.XMLParser.ErrorCode.attributeRedefinedError`.
    pub const ATTRIBUTE_REDEFINED_ERROR: XmlParserErrorCode = XmlParserErrorCode(42);

    /// `Foundation.XMLParser.ErrorCode.literalNotStartedError`.
    pub const LITERAL_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(43);

    /// `Foundation.XMLParser.ErrorCode.literalNotFinishedError`.
    pub const LITERAL_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(44);

    /// `Foundation.XMLParser.ErrorCode.commentNotFinishedError`.
    pub const COMMENT_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(45);

    /// `Foundation.XMLParser.ErrorCode.processingInstructionNotStartedError`.
    pub const PROCESSING_INSTRUCTION_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(46);

    /// `Foundation.XMLParser.ErrorCode.processingInstructionNotFinishedError`.
    pub const PROCESSING_INSTRUCTION_NOT_FINISHED_ERROR: XmlParserErrorCode =
        XmlParserErrorCode(47);

    /// `Foundation.XMLParser.ErrorCode.notationNotStartedError`.
    pub const NOTATION_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(48);

    /// `Foundation.XMLParser.ErrorCode.notationNotFinishedError`.
    pub const NOTATION_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(49);

    /// `Foundation.XMLParser.ErrorCode.attributeListNotStartedError`.
    pub const ATTRIBUTE_LIST_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(50);

    /// `Foundation.XMLParser.ErrorCode.attributeListNotFinishedError`.
    pub const ATTRIBUTE_LIST_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(51);

    /// `Foundation.XMLParser.ErrorCode.mixedContentDeclNotStartedError`.
    pub const MIXED_CONTENT_DECL_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(52);

    /// `Foundation.XMLParser.ErrorCode.mixedContentDeclNotFinishedError`.
    pub const MIXED_CONTENT_DECL_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(53);

    /// `Foundation.XMLParser.ErrorCode.elementContentDeclNotStartedError`.
    pub const ELEMENT_CONTENT_DECL_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(54);

    /// `Foundation.XMLParser.ErrorCode.elementContentDeclNotFinishedError`.
    pub const ELEMENT_CONTENT_DECL_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(55);

    /// `Foundation.XMLParser.ErrorCode.xmlDeclNotStartedError`.
    pub const XML_DECL_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(56);

    /// `Foundation.XMLParser.ErrorCode.xmlDeclNotFinishedError`.
    pub const XML_DECL_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(57);

    /// `Foundation.XMLParser.ErrorCode.conditionalSectionNotStartedError`.
    pub const CONDITIONAL_SECTION_NOT_STARTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(58);

    /// `Foundation.XMLParser.ErrorCode.conditionalSectionNotFinishedError`.
    pub const CONDITIONAL_SECTION_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(59);

    /// `Foundation.XMLParser.ErrorCode.externalSubsetNotFinishedError`.
    pub const EXTERNAL_SUBSET_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(60);

    /// `Foundation.XMLParser.ErrorCode.doctypeDeclNotFinishedError`.
    pub const DOCTYPE_DECL_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(61);

    /// `Foundation.XMLParser.ErrorCode.misplacedCDATAEndStringError`.
    pub const MISPLACED_CDATA_END_STRING_ERROR: XmlParserErrorCode = XmlParserErrorCode(62);

    /// `Foundation.XMLParser.ErrorCode.cdataNotFinishedError`.
    pub const CDATA_NOT_FINISHED_ERROR: XmlParserErrorCode = XmlParserErrorCode(63);

    /// `Foundation.XMLParser.ErrorCode.misplacedXMLDeclarationError`.
    pub const MISPLACED_XML_DECLARATION_ERROR: XmlParserErrorCode = XmlParserErrorCode(64);

    /// `Foundation.XMLParser.ErrorCode.spaceRequiredError`.
    pub const SPACE_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(65);

    /// `Foundation.XMLParser.ErrorCode.separatorRequiredError`.
    pub const SEPARATOR_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(66);

    /// `Foundation.XMLParser.ErrorCode.nmtokenRequiredError`.
    pub const NMTOKEN_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(67);

    /// `Foundation.XMLParser.ErrorCode.nameRequiredError`.
    pub const NAME_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(68);

    /// `Foundation.XMLParser.ErrorCode.pcdataRequiredError`.
    pub const PCDATA_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(69);

    /// `Foundation.XMLParser.ErrorCode.uriRequiredError`.
    pub const URI_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(70);

    /// `Foundation.XMLParser.ErrorCode.publicIdentifierRequiredError`.
    pub const PUBLIC_IDENTIFIER_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(71);

    /// `Foundation.XMLParser.ErrorCode.ltRequiredError`.
    pub const LT_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(72);

    /// `Foundation.XMLParser.ErrorCode.gtRequiredError`.
    pub const GT_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(73);

    /// `Foundation.XMLParser.ErrorCode.ltSlashRequiredError`.
    pub const LT_SLASH_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(74);

    /// `Foundation.XMLParser.ErrorCode.equalExpectedError`.
    pub const EQUAL_EXPECTED_ERROR: XmlParserErrorCode = XmlParserErrorCode(75);

    /// `Foundation.XMLParser.ErrorCode.tagNameMismatchError`.
    pub const TAG_NAME_MISMATCH_ERROR: XmlParserErrorCode = XmlParserErrorCode(76);

    /// `Foundation.XMLParser.ErrorCode.unfinishedTagError`.
    pub const UNFINISHED_TAG_ERROR: XmlParserErrorCode = XmlParserErrorCode(77);

    /// `Foundation.XMLParser.ErrorCode.standaloneValueError`.
    pub const STANDALONE_VALUE_ERROR: XmlParserErrorCode = XmlParserErrorCode(78);

    /// `Foundation.XMLParser.ErrorCode.invalidEncodingNameError`.
    pub const INVALID_ENCODING_NAME_ERROR: XmlParserErrorCode = XmlParserErrorCode(79);

    /// `Foundation.XMLParser.ErrorCode.commentContainsDoubleHyphenError`.
    pub const COMMENT_CONTAINS_DOUBLE_HYPHEN_ERROR: XmlParserErrorCode = XmlParserErrorCode(80);

    /// `Foundation.XMLParser.ErrorCode.invalidEncodingError`.
    pub const INVALID_ENCODING_ERROR: XmlParserErrorCode = XmlParserErrorCode(81);
}

impl XmlParserErrorCode {
    /// `Foundation.XMLParser.ErrorCode.externalStandaloneEntityError`.
    pub const EXTERNAL_STANDALONE_ENTITY_ERROR: XmlParserErrorCode = XmlParserErrorCode(82);

    /// `Foundation.XMLParser.ErrorCode.invalidConditionalSectionError`.
    pub const INVALID_CONDITIONAL_SECTION_ERROR: XmlParserErrorCode = XmlParserErrorCode(83);

    /// `Foundation.XMLParser.ErrorCode.entityValueRequiredError`.
    pub const ENTITY_VALUE_REQUIRED_ERROR: XmlParserErrorCode = XmlParserErrorCode(84);

    /// `Foundation.XMLParser.ErrorCode.notWellBalancedError`.
    pub const NOT_WELL_BALANCED_ERROR: XmlParserErrorCode = XmlParserErrorCode(85);

    /// `Foundation.XMLParser.ErrorCode.extraContentError`.
    pub const EXTRA_CONTENT_ERROR: XmlParserErrorCode = XmlParserErrorCode(86);

    /// `Foundation.XMLParser.ErrorCode.invalidCharacterInEntityError`.
    pub const INVALID_CHARACTER_IN_ENTITY_ERROR: XmlParserErrorCode = XmlParserErrorCode(87);

    /// `Foundation.XMLParser.ErrorCode.parsedEntityRefInInternalError`.
    pub const PARSED_ENTITY_REF_IN_INTERNAL_ERROR: XmlParserErrorCode = XmlParserErrorCode(88);

    /// `Foundation.XMLParser.ErrorCode.entityRefLoopError`.
    pub const ENTITY_REF_LOOP_ERROR: XmlParserErrorCode = XmlParserErrorCode(89);

    /// `Foundation.XMLParser.ErrorCode.entityBoundaryError`.
    pub const ENTITY_BOUNDARY_ERROR: XmlParserErrorCode = XmlParserErrorCode(90);

    /// `Foundation.XMLParser.ErrorCode.invalidURIError`.
    pub const INVALID_URI_ERROR: XmlParserErrorCode = XmlParserErrorCode(91);

    /// `Foundation.XMLParser.ErrorCode.uriFragmentError`.
    pub const URI_FRAGMENT_ERROR: XmlParserErrorCode = XmlParserErrorCode(92);

    /// `Foundation.XMLParser.ErrorCode.noDTDError`.
    pub const NO_DTD_ERROR: XmlParserErrorCode = XmlParserErrorCode(94);

    /// `Foundation.XMLParser.ErrorCode.delegateAbortedParseError`.
    pub const DELEGATE_ABORTED_PARSE_ERROR: XmlParserErrorCode = XmlParserErrorCode(512);
}

/// `Foundation.XMLParser.ExternalEntityResolvingPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.XMLParser.ExternalEntityResolvingPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XmlParserExternalEntityResolvingPolicy(pub usize);

impl XmlParserExternalEntityResolvingPolicy {
    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.never`.
    pub const NEVER: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(0);

    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.noNetwork`.
    pub const NO_NETWORK: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(1);

    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.sameOriginOnly`.
    pub const SAME_ORIGIN_ONLY: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(2);

    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.always`.
    pub const ALWAYS: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(3);
}
