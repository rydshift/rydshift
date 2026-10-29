//! AppKit, the Mac's interface.
//!
//! Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
//! `pixi run generate:apple` writes it again; never edit it.

use std::marker::PhantomData;

use crate::apple::available::{SinceMacos15_2, SinceMacos15_4, SinceMacos26_0};
use crate::apple::core_graphics::{
    CgColor, CgColorSpace, CgContext, CgEvent, CgImage, CgPath, CgPoint, CgRect, CgSize,
};
use crate::apple::foundation::{
    AffineTransform, AnyNsCopying, AttributeScopesFoundationAttributes, AttributedString,
    AttributedStringMarkdownParsingOptions, Bundle, Calendar, CharacterSet, ComparisonResult, Date,
    FileWrapper, Formatter, IndexPath, IndexSet, Locale, Notification, NotificationCenter,
    NsAppleEventDescriptor, NsArray, NsAttributedString, NsAttributedStringKey, NsCoder,
    NsComparisonPredicateModifier, NsEdgeInsets, NsException, NsExceptionName, NsExpression,
    NsExtensionContext, NsFileVersion, NsItemProvider, NsItemProviderRepresentationVisibility,
    NsMutableArray, NsMutableAttributedString, NsMutableData, NsMutableDictionary,
    NsNotificationName, NsNumber, NsObject, NsOrthography, NsPredicate, NsRange,
    NsScriptObjectSpecifier, NsSortDescriptor, NsTextCheckingResult, NsUserActivity, NsValue,
    OperationQueue, Progress, RunLoopMode, TimeZone, UndoManager, Url, UserDefaults,
};
use crate::apple::host::{Absent, Error, MainThread, Platform};
use crate::apple::task::Pending;

include!("includes_1.rs");
include!("includes_2.rs");
