// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { SVGSVGElement } from "./part-002.ts";
import type { SVGScriptElement } from "./part-003.ts";
import type { FontFaceSet } from "./part-005.ts";
import type { CSSStyleSheet, CaretPosition, StyleSheetList, ViewTransition } from "./part-007.ts";
import type { Event, HTMLCollection, Node, NodeList } from "./part-008.ts";
import type { Attr, CDATASection, Comment, Element, NodeIterator, ProcessingInstruction, Range, Text, TreeWalker, XPathExpression, XPathResult } from "./part-010.ts";
import type { HTMLAllCollection, HTMLElement } from "./part-014.ts";
import type { HTMLHeadElement } from "./part-015.ts";
import type { HTMLScriptElement } from "./part-018.ts";
import type { CustomElementRegistry } from "./part-019.ts";
import type { Location } from "./part-020.ts";
import type { FragmentDirective, Selection } from "./part-027.ts";
import type { TrustedHTML, URL } from "./part-029.ts";
import type { Animation, DocumentTimeline } from "./part-030.ts";
import type { AriaNotificationOptions } from "./part-040.ts";
import type { CaretPositionFromPointOptions } from "./part-041.ts";
import type { DocumentReadyState } from "./part-042.ts";
import type { DocumentVisibilityState, ElementCreationOptions } from "./part-043.ts";
import type { GetHTMLOptions } from "./part-045.ts";
import type { ImportNodeOptions } from "./part-046.ts";
import type { ParseHTMLUnsafeOptions } from "./part-049.ts";
import type { SetHTMLOptions, SetHTMLUnsafeOptions, ShadowRootMode, SlotAssignmentMode, StartViewTransitionOptions } from "./part-053.ts";

export interface Document extends Node {
	readonly implementation: DOMImplementation;
	readonly URL: string;
	readonly documentURI: string;
	readonly compatMode: string;
	readonly characterSet: string;
	readonly contentType: string;
	readonly doctype: DocumentType | null;
	readonly documentElement: Element | null;
	getElementsByTagName(qualifiedName: string): HTMLCollection;
	getElementsByTagNameNS(namespace: string | null, localName: string): HTMLCollection;
	getElementsByClassName(classNames: string): HTMLCollection;
	createElement(localName: string, options?: string | ElementCreationOptions): Element;
	createElementNS(namespace: string | null, qualifiedName: string, options?: string | ElementCreationOptions): Element;
	createDocumentFragment(): DocumentFragment;
	createTextNode(data: string): Text;
	createCDATASection(data: string): CDATASection;
	createComment(data: string): Comment;
	createProcessingInstruction(target: string, data: string): ProcessingInstruction;
	importNode(node: Node, options?: boolean | ImportNodeOptions): Node;
	adoptNode(node: Node): Node;
	createAttribute(localName: string): Attr;
	createAttributeNS(namespace: string | null, qualifiedName: string): Attr;
	createEvent(interface_: string): Event;
	createRange(): Range;
	createNodeIterator(root: Node, whatToShow?: number, filter?: Function | { acceptNode(...args: never[]): unknown } | null): NodeIterator;
	createTreeWalker(root: Node, whatToShow?: number, filter?: Function | { acceptNode(...args: never[]): unknown } | null): TreeWalker;
	readonly rootElement?: SVGSVGElement | null;
	startViewTransition?(callbackOptions?: Function | StartViewTransitionOptions): ViewTransition;
	readonly activeViewTransition?: ViewTransition | null;
	elementFromPoint(x: number, y: number): Element | null;
	elementsFromPoint(x: number, y: number): Iterable<Element>;
	caretPositionFromPoint?(x: number, y: number, options?: CaretPositionFromPointOptions): CaretPosition | null;
	readonly scrollingElement: Element | null;
	readonly fullscreenEnabled?: boolean;
	readonly fullscreen?: boolean;
	exitFullscreen?(): Promise<void> | void;
	onfullscreenchange?: unknown;
	onfullscreenerror?: unknown;
	readonly location: Location | null;
	domain?: string;
	readonly referrer: string;
	cookie: string;
	readonly lastModified: string;
	readonly readyState: DocumentReadyState;
	title: string;
	dir: string;
	body: HTMLElement | null;
	readonly head: HTMLHeadElement | null;
	readonly images: HTMLCollection;
	readonly embeds: HTMLCollection;
	readonly plugins: HTMLCollection;
	readonly links: HTMLCollection;
	readonly forms: HTMLCollection;
	readonly scripts: HTMLCollection;
	getElementsByName(elementName: string): NodeList;
	readonly currentScript: HTMLScriptElement | SVGScriptElement | null;
	open(unused1?: string, unused2?: string): Document;
	close(): void;
	write?(...text: (TrustedHTML | string)[]): void;
	writeln?(...text: (TrustedHTML | string)[]): void;
	hasFocus(): boolean;
	designMode: string;
	execCommand?(commandId: string, showUI?: boolean, value?: string): boolean;
	queryCommandEnabled?(commandId: string): boolean;
	queryCommandIndeterm?(commandId: string): boolean;
	queryCommandState?(commandId: string): boolean;
	queryCommandSupported?(commandId: string): boolean;
	queryCommandValue?(commandId: string): string;
	readonly hidden: boolean;
	readonly visibilityState: DocumentVisibilityState;
	onreadystatechange: unknown;
	onvisibilitychange: unknown;
	fgColor?: string;
	linkColor?: string;
	vlinkColor?: string;
	alinkColor?: string;
	bgColor?: string;
	readonly anchors?: HTMLCollection;
	readonly applets?: HTMLCollection;
	clear?(): void;
	captureEvents?(): void;
	releaseEvents?(): void;
	readonly all?: HTMLAllCollection;
	onfreeze?: unknown;
	onresume?: unknown;
	readonly wasDiscarded?: boolean;
	readonly pictureInPictureEnabled?: boolean;
	exitPictureInPicture?(): Promise<void>;
	onpointerlockchange?: unknown;
	onpointerlockerror?: unknown;
	exitPointerLock?(): void;
	readonly prerendering?: boolean;
	onprerenderingchange?: unknown;
	hasUnpartitionedCookieAccess?(): Promise<boolean>;
	readonly fragmentDirective?: FragmentDirective;
	getSelection(): Selection | null;
	hasStorageAccess(): Promise<boolean>;
	requestStorageAccess(): Promise<void>;
	hasPrivateToken?(issuer: string | URL): Promise<boolean>;
	hasRedemptionRecord?(issuer: string | URL): Promise<boolean>;
	readonly timeline: DocumentTimeline;
	readonly fonts: FontFaceSet;
	getElementById(elementId: string): Element | null;
	readonly styleSheets: StyleSheetList;
	adoptedStyleSheets: Iterable<CSSStyleSheet>;
	readonly customElementRegistry?: CustomElementRegistry | null;
	readonly fullscreenElement?: Element | null;
	readonly activeElement: Element | null;
	readonly pictureInPictureElement?: Element | null;
	readonly pointerLockElement?: Element | null;
	getAnimations(): Iterable<Animation>;
	readonly children: HTMLCollection;
	readonly firstElementChild: Element | null;
	readonly lastElementChild: Element | null;
	readonly childElementCount: number;
	prepend(...nodes: (Node | string)[]): void;
	append(...nodes: (Node | string)[]): void;
	replaceChildren(...nodes: (Node | string)[]): void;
	moveBefore?(node: Node, child: Node | null): void;
	querySelector(selectors: string): Element | null;
	querySelectorAll(selectors: string): NodeList;
	createExpression(expression: string, resolver?: Function | { lookupNamespaceURI(...args: never[]): unknown } | null): XPathExpression;
	createNSResolver?(nodeResolver: Node): Node;
	evaluate(expression: string, contextNode: Node, resolver?: Function | { lookupNamespaceURI(...args: never[]): unknown } | null, type?: number, result?: XPathResult | null): XPathResult;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
	onauxclick?: unknown;
	onbeforeinput: unknown;
	onbeforematch?: unknown;
	onblur: unknown;
	onclick: unknown;
	oncontextmenu?: unknown;
	oncopy: unknown;
	oncut: unknown;
	ondblclick: unknown;
	onfocus: unknown;
	oninput: unknown;
	onkeydown: unknown;
	onkeypress?: unknown;
	onkeyup: unknown;
	onmousedown: unknown;
	onmouseenter: unknown;
	onmouseleave: unknown;
	onmousemove: unknown;
	onmouseout: unknown;
	onmouseover: unknown;
	onmouseup: unknown;
	onpaste: unknown;
	onscroll: unknown;
	onscrollend?: unknown;
	onsecuritypolicyviolation: unknown;
	onwheel?: unknown;
	onpointerover: unknown;
	onpointerenter: unknown;
	onpointerdown: unknown;
	onpointermove: unknown;
	onpointerrawupdate?: unknown;
	onpointerup: unknown;
	onpointercancel: unknown;
	onpointerout: unknown;
	onpointerleave: unknown;
	ongotpointercapture: unknown;
	onlostpointercapture: unknown;
	onselectstart?: unknown;
	onselectionchange: unknown;
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
	onbeforexrselect?: unknown;
	ariaNotify?(announcement: string, options?: AriaNotificationOptions): void;
}

export interface DocumentConstructor extends Function {
	new (): Document;
	readonly prototype: Document;
	parseHTMLUnsafe?(html: TrustedHTML | string, options?: ParseHTMLUnsafeOptions): Document;
	parseHTML?(html: string, options?: SetHTMLOptions): Document;
}

export interface XMLDocument extends Document {

}

export interface XMLDocumentConstructor extends Function {
	readonly prototype: XMLDocument;
}

export interface DOMImplementation {
	createDocumentType(name: string, publicId: string, systemId: string): DocumentType;
	createDocument(namespace: string | null, qualifiedName: string, doctype?: DocumentType | null): XMLDocument;
	createHTMLDocument(title?: string): Document;
	hasFeature(): boolean;
}

export interface DOMImplementationConstructor extends Function {
	readonly prototype: DOMImplementation;
}

export interface DocumentType extends Node {
	readonly name: string;
	readonly publicId: string;
	readonly systemId: string;
	before(...nodes: (Node | string)[]): void;
	after(...nodes: (Node | string)[]): void;
	replaceWith(...nodes: (Node | string)[]): void;
	remove(): void;
}

export interface DocumentTypeConstructor extends Function {
	readonly prototype: DocumentType;
}

export interface DocumentFragment extends Node {
	getElementById(elementId: string): Element | null;
	readonly children: HTMLCollection;
	readonly firstElementChild: Element | null;
	readonly lastElementChild: Element | null;
	readonly childElementCount: number;
	prepend(...nodes: (Node | string)[]): void;
	append(...nodes: (Node | string)[]): void;
	replaceChildren(...nodes: (Node | string)[]): void;
	moveBefore?(node: Node, child: Node | null): void;
	querySelector(selectors: string): Element | null;
	querySelectorAll(selectors: string): NodeList;
}

export interface DocumentFragmentConstructor extends Function {
	new (): DocumentFragment;
	readonly prototype: DocumentFragment;
}

export interface ShadowRoot extends DocumentFragment {
	readonly mode: ShadowRootMode;
	readonly delegatesFocus: boolean;
	readonly serializable?: boolean;
	readonly slotAssignment: SlotAssignmentMode;
	readonly clonable?: boolean;
	readonly host: Element;
	setHTML?(html: string, options?: SetHTMLOptions): void;
	setHTMLUnsafe?(html: TrustedHTML | string, options?: SetHTMLUnsafeOptions): void;
	getHTML?(options?: GetHTMLOptions): string;
	innerHTML: TrustedHTML | string;
	readonly styleSheets: StyleSheetList;
	adoptedStyleSheets: Iterable<CSSStyleSheet>;
	readonly customElementRegistry?: CustomElementRegistry | null;
	readonly fullscreenElement?: Element | null;
	readonly activeElement: Element | null;
	readonly pictureInPictureElement?: Element | null;
	readonly pointerLockElement?: Element | null;
	getAnimations(): Iterable<Animation>;
}

export interface ShadowRootConstructor extends Function {
	readonly prototype: ShadowRoot;
}

