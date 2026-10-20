// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSStyleDeclaration, CSSStyleSheet } from "./part-008.ts";
import type { StylePropertyMap } from "./part-013.ts";
import type { HTMLCollection, NodeList } from "./part-021.ts";
import type { DOMTokenList, Element } from "./part-023.ts";
import type { EditContext } from "./part-026.ts";
import type { HTMLOptGroupElement, HTMLOptionElement } from "./part-031.ts";
import type { ElementInternals } from "./part-032.ts";
import type { FocusOptions } from "./part-043.ts";
import type { ShowPopoverOptions, TogglePopoverOptions } from "./part-053.ts";

export interface RadioNodeList extends NodeList {
	value: string;
}

export interface RadioNodeListConstructor extends Function {
	readonly prototype: RadioNodeList;
}

export interface HTMLOptionsCollection extends Omit<HTMLCollection, "length"> {
	length: number;
	add(element: HTMLOptionElement | HTMLOptGroupElement, before?: HTMLElement | number | null): void;
	remove(index: number): void;
	selectedIndex: number;
}

export interface HTMLOptionsCollectionConstructor extends Function {
	readonly prototype: HTMLOptionsCollection;
}

export interface DOMStringList {
	readonly length: number;
	item(index: number): string | null;
	contains(string: string): boolean;
}

export interface DOMStringListConstructor extends Function {
	readonly prototype: DOMStringList;
}

export interface HTMLElement extends Element {
	title: string;
	lang: string;
	translate: boolean;
	dir: string;
	hidden: boolean | number | string | null;
	inert: boolean;
	click(): void;
	accessKey: string;
	readonly accessKeyLabel?: string;
	draggable: boolean;
	spellcheck: boolean;
	writingSuggestions?: string;
	autocapitalize?: string;
	autocorrect?: boolean;
	innerText: string;
	outerText: string;
	attachInternals(): ElementInternals;
	showPopover?(options?: ShowPopoverOptions): void;
	hidePopover?(): void;
	togglePopover?(options?: TogglePopoverOptions | boolean): boolean;
	popover?: string | null;
	editContext?: EditContext | null;
	readonly offsetParent: Element | null;
	readonly offsetTop: number;
	readonly offsetLeft: number;
	readonly offsetWidth: number;
	readonly offsetHeight: number;
	readonly style: CSSStyleDeclaration;
	readonly attributeStyleMap?: StylePropertyMap;
	onselectstart?: unknown;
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
	onbeforetoggle?: unknown;
	onblur: unknown;
	onchange: unknown;
	onclick: unknown;
	oncommand?: unknown;
	oncontextmenu?: unknown;
	oncopy: unknown;
	oncut: unknown;
	ondblclick: unknown;
	ondrag: unknown;
	ondragend: unknown;
	ondragenter: unknown;
	ondragleave: unknown;
	ondragover: unknown;
	ondragstart: unknown;
	ondrop: unknown;
	onerror: unknown;
	onfocus: unknown;
	oninput: unknown;
	onkeydown: unknown;
	onkeypress?: unknown;
	onkeyup: unknown;
	onload: unknown;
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
	ontoggle: unknown;
	onwheel?: unknown;
	virtualKeyboardPolicy?: string;
	contentEditable: string;
	enterKeyHint: string;
	readonly isContentEditable: boolean;
	inputMode: string;
	readonly dataset: DOMStringMap;
	nonce: string;
	autofocus: boolean;
	tabIndex: number;
	focus(options?: FocusOptions): void;
	blur(): void;
}

export interface HTMLElementConstructor extends Function {
	readonly prototype: HTMLElement;
}

export interface HTMLUnknownElement extends HTMLElement {

}

export interface HTMLUnknownElementConstructor extends Function {
	readonly prototype: HTMLUnknownElement;
}

export interface DOMStringMap {

}

export interface DOMStringMapConstructor extends Function {
	readonly prototype: DOMStringMap;
}

export interface HTMLHtmlElement extends HTMLElement {
	version: string;
}

export interface HTMLHtmlElementConstructor extends Function {
	readonly prototype: HTMLHtmlElement;
}

export interface HTMLHeadElement extends HTMLElement {

}

export interface HTMLHeadElementConstructor extends Function {
	readonly prototype: HTMLHeadElement;
}

export interface HTMLTitleElement extends HTMLElement {
	text: string;
}

export interface HTMLTitleElementConstructor extends Function {
	readonly prototype: HTMLTitleElement;
}

export interface HTMLBaseElement extends HTMLElement {
	href: string;
	target: string;
}

export interface HTMLBaseElementConstructor extends Function {
	readonly prototype: HTMLBaseElement;
}

export interface HTMLLinkElement extends HTMLElement {
	href: string;
	crossOrigin: string | null;
	rel: string;
	as: string;
	readonly relList: DOMTokenList;
	media: string;
	integrity: string;
	hreflang: string;
	type: string;
	readonly sizes: DOMTokenList;
	imageSrcset: string;
	imageSizes: string;
	referrerPolicy: string;
	readonly blocking?: DOMTokenList;
	disabled: boolean;
	fetchPriority?: string;
	charset: string;
	rev: string;
	target: string;
	readonly sheet: CSSStyleSheet | null;
}

export interface HTMLLinkElementConstructor extends Function {
	readonly prototype: HTMLLinkElement;
}

export interface HTMLMetaElement extends HTMLElement {
	name: string;
	httpEquiv: string;
	content: string;
	media: string;
	scheme: string;
}

export interface HTMLMetaElementConstructor extends Function {
	readonly prototype: HTMLMetaElement;
}

export interface HTMLStyleElement extends HTMLElement {
	disabled: boolean;
	media: string;
	readonly blocking?: DOMTokenList;
	type: string;
	readonly sheet: CSSStyleSheet | null;
}

export interface HTMLStyleElementConstructor extends Function {
	readonly prototype: HTMLStyleElement;
}

export interface HTMLBodyElement extends HTMLElement {
	onorientationchange?: unknown;
	text: string;
	link: string;
	vLink: string;
	aLink: string;
	bgColor: string;
	background: string;
	onafterprint: unknown;
	onbeforeprint: unknown;
	onbeforeunload?: unknown;
	onhashchange: unknown;
	onlanguagechange: unknown;
	onmessage: unknown;
	onmessageerror: unknown;
	onoffline: unknown;
	ononline: unknown;
	onpagehide: unknown;
	onpagereveal?: unknown;
	onpageshow: unknown;
	onpageswap?: unknown;
	onpopstate: unknown;
	onrejectionhandled: unknown;
	onstorage: unknown;
	onunhandledrejection: unknown;
	onunload: unknown;
	ongamepadconnected?: unknown;
	ongamepaddisconnected?: unknown;
}

export interface HTMLBodyElementConstructor extends Function {
	readonly prototype: HTMLBodyElement;
}

export interface HTMLHeadingElement extends HTMLElement {
	align: string;
}

export interface HTMLHeadingElementConstructor extends Function {
	readonly prototype: HTMLHeadingElement;
}

export interface HTMLParagraphElement extends HTMLElement {
	align: string;
}

export interface HTMLParagraphElementConstructor extends Function {
	readonly prototype: HTMLParagraphElement;
}

export interface HTMLHRElement extends HTMLElement {
	align: string;
	color?: string;
	noShade: boolean;
	size: string;
	width: string;
}

export interface HTMLHRElementConstructor extends Function {
	readonly prototype: HTMLHRElement;
}

export interface HTMLPreElement extends HTMLElement {
	width: number;
}

export interface HTMLPreElementConstructor extends Function {
	readonly prototype: HTMLPreElement;
}

export interface HTMLQuoteElement extends HTMLElement {
	cite: string;
}

export interface HTMLQuoteElementConstructor extends Function {
	readonly prototype: HTMLQuoteElement;
}

export interface HTMLOListElement extends HTMLElement {
	reversed: boolean;
	start: number;
	type: string;
	compact: boolean;
}

export interface HTMLOListElementConstructor extends Function {
	readonly prototype: HTMLOListElement;
}

export interface HTMLUListElement extends HTMLElement {
	compact: boolean;
	type: string;
}

export interface HTMLUListElementConstructor extends Function {
	readonly prototype: HTMLUListElement;
}

export interface HTMLMenuElement extends HTMLElement {
	compact: boolean;
}

export interface HTMLMenuElementConstructor extends Function {
	readonly prototype: HTMLMenuElement;
}

export interface HTMLLIElement extends HTMLElement {
	value: number;
	type: string;
}

export interface HTMLLIElementConstructor extends Function {
	readonly prototype: HTMLLIElement;
}

export interface HTMLDListElement extends HTMLElement {
	compact: boolean;
}

export interface HTMLDListElementConstructor extends Function {
	readonly prototype: HTMLDListElement;
}

export interface HTMLDivElement extends HTMLElement {
	align: string;
}

export interface HTMLDivElementConstructor extends Function {
	readonly prototype: HTMLDivElement;
}

