// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { FragmentDirective } from "./part-000.ts";
import type { Animation, DocumentTimeline, Selection } from "./part-003.ts";
import type { TrustedHTML } from "./part-005.ts";
import type { CSSStyleSheet, StyleSheetList } from "./part-008.ts";
import type { FontFaceSet } from "./part-009.ts";
import type { SVGSVGElement } from "./part-019.ts";
import type { SVGScriptElement } from "./part-020.ts";
import type { Event, HTMLCollection, Node, NodeList } from "./part-021.ts";
import type { Attr, CDATASection, Comment, Element, NodeIterator, ProcessingInstruction, Range, Text, TreeWalker, XPathExpression, XPathResult } from "./part-023.ts";
import type { ViewTransition } from "./part-024.ts";
import type { HTMLAllCollection } from "./part-027.ts";
import type { HTMLElement, HTMLHeadElement } from "./part-028.ts";
import type { HTMLScriptElement } from "./part-031.ts";
import type { CustomElementRegistry } from "./part-032.ts";
import type { Location } from "./part-033.ts";
import type { CaretPosition, URL } from "./part-038.ts";
import type { AriaNotificationOptions } from "./part-040.ts";
import type { CaretPositionFromPointOptions } from "./part-041.ts";
import type { DocumentReadyState, DocumentVisibilityState } from "./part-042.ts";
import type { ElementCreationOptions } from "./part-043.ts";
import type { GetHTMLOptions } from "./part-045.ts";
import type { ImportNodeOptions } from "./part-046.ts";
import type { ParseHTMLUnsafeOptions } from "./part-049.ts";
import type { SetHTMLOptions } from "./part-052.ts";
import type { SetHTMLUnsafeOptions, ShadowRootMode, SlotAssignmentMode, StartViewTransitionOptions } from "./part-053.ts";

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
	readonly fragmentDirective?: FragmentDirective;
	readonly prerendering?: boolean;
	onprerenderingchange?: unknown;
	readonly fullscreenEnabled?: boolean;
	readonly fullscreen?: boolean;
	exitFullscreen?(): Promise<void> | void;
	onfullscreenchange?: unknown;
	onfullscreenerror?: unknown;
	getSelection(): Selection | null;
	readonly timeline: DocumentTimeline;
	readonly pictureInPictureEnabled?: boolean;
	exitPictureInPicture?(): Promise<void>;
	onpointerlockchange?: unknown;
	onpointerlockerror?: unknown;
	exitPointerLock?(): void;
	onfreeze?: unknown;
	onresume?: unknown;
	readonly wasDiscarded?: boolean;
	hasStorageAccess(): Promise<boolean>;
	requestStorageAccess(): Promise<void>;
	readonly rootElement?: SVGSVGElement | null;
	startViewTransition?(callbackOptions?: Function | StartViewTransitionOptions): ViewTransition;
	readonly activeViewTransition?: ViewTransition | null;
	hasUnpartitionedCookieAccess?(): Promise<boolean>;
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
	hasPrivateToken?(issuer: string | URL): Promise<boolean>;
	hasRedemptionRecord?(issuer: string | URL): Promise<boolean>;
	elementFromPoint(x: number, y: number): Element | null;
	elementsFromPoint(x: number, y: number): Iterable<Element>;
	caretPositionFromPoint?(x: number, y: number, options?: CaretPositionFromPointOptions): CaretPosition | null;
	readonly scrollingElement: Element | null;
	ariaNotify?(announcement: string, options?: AriaNotificationOptions): void;
	readonly fonts: FontFaceSet;
	getElementById(elementId: string): Element | null;
	readonly fullscreenElement?: Element | null;
	getAnimations(): Iterable<Animation>;
	readonly pictureInPictureElement?: Element | null;
	readonly pointerLockElement?: Element | null;
	readonly styleSheets: StyleSheetList;
	adoptedStyleSheets: Iterable<CSSStyleSheet>;
	readonly customElementRegistry?: CustomElementRegistry | null;
	readonly activeElement: Element | null;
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
	onselectstart?: unknown;
	onselectionchange: unknown;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
	onbeforexrselect?: unknown;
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
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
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
	readonly fullscreenElement?: Element | null;
	getAnimations(): Iterable<Animation>;
	readonly pictureInPictureElement?: Element | null;
	readonly pointerLockElement?: Element | null;
	readonly styleSheets: StyleSheetList;
	adoptedStyleSheets: Iterable<CSSStyleSheet>;
	readonly customElementRegistry?: CustomElementRegistry | null;
	readonly activeElement: Element | null;
}

export interface ShadowRootConstructor extends Function {
	readonly prototype: ShadowRoot;
}

