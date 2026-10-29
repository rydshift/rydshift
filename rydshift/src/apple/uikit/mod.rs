//! UIKit, the interface of iOS and Mac Catalyst.
//!
//! Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
//! `pixi run generate:apple` writes it again; never edit it.

use std::marker::PhantomData;

use crate::apple::available::{
    SinceIos18_1Catalyst18_1, SinceIos18_2Catalyst18_2, SinceIos18_3Catalyst18_3,
    SinceIos18_4Catalyst18_4, SinceIos26_0Catalyst26_0, SinceIos26_1, SinceIos26_1Catalyst26_1,
    SinceIos26_4Catalyst26_4,
};
use crate::apple::core_graphics::{
    CgAffineTransform, CgBlendMode, CgColor, CgContext, CgImage, CgLineCap, CgLineJoin, CgPath,
    CgPoint, CgRect, CgSize, CgVector,
};
use crate::apple::foundation::{
    AnyNsCopying, AnyNsItemProviderWriting, AttributeContainer,
    AttributeScopesFoundationAttributes, AttributedString, AttributedStringMarkdownParsingOptions,
    Bundle, Calendar, CharacterSet, ComparisonResult, Date, DateComponents, DateInterval,
    FileWrapper, IndexPath, IndexSet, Locale, LocaleLanguage, LocalizedStringResource,
    NsAttributedString, NsAttributedStringKey, NsCoder, NsDecimalNumber, NsExceptionName,
    NsExtensionContext, NsFileVersion, NsIndexPath, NsItemProvider,
    NsItemProviderRepresentationVisibility, NsMutableAttributedString, NsNotificationName,
    NsNumber, NsObject, NsPredicate, NsRange, NsStringCompareOptions, NsUserActivity, NsValue,
    Operation, OperationQueue, Progress, RunLoopMode, TimeZone, UndoManager, Url, Uuid,
};
use crate::apple::host::{Absent, Error, MainThread, Platform};
use crate::apple::task::Pending;

include!("includes_1.rs");
include!("includes_2.rs");
