// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSStyleSheet } from "./part-007.ts";
import type { DOMTokenList } from "./part-010.ts";
import type { HTMLElement } from "./part-014.ts";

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
	ongamepadconnected?: unknown;
	ongamepaddisconnected?: unknown;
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

export interface HTMLAnchorElement extends HTMLElement {
	download: string;
	ping?: string;
	rel: string;
	readonly relList: DOMTokenList;
	text: string;
	referrerPolicy: string;
	coords: string;
	charset: string;
	name: string;
	rev: string;
	shape: string;
	attributionSourceId?: number;
	readonly origin: string;
	protocol: string;
	username: string;
	password: string;
	host: string;
	hostname: string;
	port: string;
	pathname: string;
	search: string;
	hash: string;
	hreflang: string;
	type: string;
	href: string;
	target: string;
}

export interface HTMLAnchorElementConstructor extends Function {
	readonly prototype: HTMLAnchorElement;
}

export interface HTMLDataElement extends HTMLElement {
	value: string;
}

export interface HTMLDataElementConstructor extends Function {
	readonly prototype: HTMLDataElement;
}

export interface HTMLTimeElement extends HTMLElement {
	dateTime: string;
}

export interface HTMLTimeElementConstructor extends Function {
	readonly prototype: HTMLTimeElement;
}

export interface HTMLSpanElement extends HTMLElement {

}

export interface HTMLSpanElementConstructor extends Function {
	readonly prototype: HTMLSpanElement;
}

export interface HTMLBRElement extends HTMLElement {
	clear: string;
}

export interface HTMLBRElementConstructor extends Function {
	readonly prototype: HTMLBRElement;
}

export interface HTMLModElement extends HTMLElement {
	cite: string;
	dateTime: string;
}

export interface HTMLModElementConstructor extends Function {
	readonly prototype: HTMLModElement;
}

export interface HTMLPictureElement extends HTMLElement {

}

export interface HTMLPictureElementConstructor extends Function {
	readonly prototype: HTMLPictureElement;
}

export interface HTMLSourceElement extends HTMLElement {
	src: string;
	type: string;
	srcset: string;
	sizes: string;
	media: string;
	width: number;
	height: number;
}

export interface HTMLSourceElementConstructor extends Function {
	readonly prototype: HTMLSourceElement;
}

export interface HTMLImageElement extends HTMLElement {
	alt: string;
	src: string;
	srcset: string;
	sizes: string;
	crossOrigin: string | null;
	useMap: string;
	isMap: boolean;
	width: number;
	height: number;
	readonly naturalWidth: number;
	readonly naturalHeight: number;
	readonly complete: boolean;
	readonly currentSrc: string;
	referrerPolicy: string;
	decoding: string;
	loading: string;
	fetchPriority?: string;
	decode(): Promise<void>;
	readonly x: number;
	readonly y: number;
	name?: string;
	lowsrc?: string;
	align?: string;
	hspace?: number;
	vspace?: number;
	longDesc?: string;
	border?: string;
}

export interface HTMLImageElementConstructor extends Function {
	readonly prototype: HTMLImageElement;
}

