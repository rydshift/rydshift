#![allow(warnings)]

use super::dom::Element;

#[derive(Debug, Clone)]
pub struct HTMLElement {
    pub element: Element,
    pub title: String,
    pub lang: String,
    pub dir: String,
    pub hidden: bool,
    pub inner_text: String,
}
impl HTMLElement {
    pub fn click(&self) {}
    pub fn focus(&self) {}
    pub fn blur(&self) {}
}

// Basic macro for defining HTML elements that wrap HTMLElement
macro_rules! define_html_element {
    ($name:ident) => {
        #[derive(Debug, Clone)]
        pub struct $name {
            pub html_element: HTMLElement,
        }
    };
}

define_html_element!(HTMLAnchorElement);
define_html_element!(HTMLAreaElement);
define_html_element!(HTMLAudioElement);
define_html_element!(HTMLBaseElement);
define_html_element!(HTMLBodyElement);
define_html_element!(HTMLBRElement);
define_html_element!(HTMLButtonElement);
define_html_element!(HTMLCanvasElement);
define_html_element!(HTMLDataElement);
define_html_element!(HTMLDataListElement);
define_html_element!(HTMLDialogElement);
define_html_element!(HTMLDivElement);
define_html_element!(HTMLDListElement);
define_html_element!(HTMLElementStub); // Avoid conflict with base HTMLElement if needed
define_html_element!(HTMLEmbedElement);
define_html_element!(HTMLFieldSetElement);
define_html_element!(HTMLFormElement);
define_html_element!(HTMLHeadElement);
define_html_element!(HTMLHeadingElement);
define_html_element!(HTMLHRElement);
define_html_element!(HTMLHtmlElement);
define_html_element!(HTMLIFrameElement);
define_html_element!(HTMLImageElement);
define_html_element!(HTMLInputElement);
define_html_element!(HTMLLabelElement);
define_html_element!(HTMLLegendElement);
define_html_element!(HTMLLIElement);
define_html_element!(HTMLLinkElement);
define_html_element!(HTMLMapElement);
define_html_element!(HTMLMediaElement);
define_html_element!(HTMLMenuElement);
define_html_element!(HTMLMetaElement);
define_html_element!(HTMLMeterElement);
define_html_element!(HTMLModElement);
define_html_element!(HTMLObjectElement);
define_html_element!(HTMLOListElement);
define_html_element!(HTMLOptGroupElement);
define_html_element!(HTMLOptionElement);
define_html_element!(HTMLOutputElement);
define_html_element!(HTMLParagraphElement);
define_html_element!(HTMLPictureElement);
define_html_element!(HTMLPreElement);
define_html_element!(HTMLProgressElement);
define_html_element!(HTMLQuoteElement);
define_html_element!(HTMLScriptElement);
define_html_element!(HTMLSelectElement);
define_html_element!(HTMLSourceElement);
define_html_element!(HTMLSpanElement);
define_html_element!(HTMLStyleElement);
define_html_element!(HTMLTableCaptionElement);
define_html_element!(HTMLTableCellElement);
define_html_element!(HTMLTableColElement);
define_html_element!(HTMLTableElement);
define_html_element!(HTMLTableRowElement);
define_html_element!(HTMLTableSectionElement);
define_html_element!(HTMLTextAreaElement);
define_html_element!(HTMLTemplateElement);
define_html_element!(HTMLTimeElement);
define_html_element!(HTMLTitleElement);
define_html_element!(HTMLTrackElement);
define_html_element!(HTMLUListElement);
define_html_element!(HTMLUnknownElement);
define_html_element!(HTMLVideoElement);

// Collections/Other
#[derive(Debug, Clone, Default)]
pub struct HTMLFormControlsCollection;
#[derive(Debug, Clone, Default)]
pub struct HTMLOptionsCollection;
#[derive(Debug, Clone, Default)]
pub struct DOMStringMap;
#[derive(Debug, Clone, Default)]
pub struct ImageData;
#[derive(Debug, Clone, Default)]
pub struct TimeRanges;
#[derive(Debug, Clone, Default)]
pub struct ValidityState;
#[derive(Debug, Clone, Default)]
pub struct RadioNodeList;
