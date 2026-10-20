// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { DOMException } from "./part-005.ts";
import type { StylePropertyMap } from "./part-013.ts";
import type { SVGAnimatedNumber, SVGGeometryElement } from "./part-018.ts";
import type { Event } from "./part-021.ts";
import type { Element, ProcessingInstruction } from "./part-023.ts";
import type { DOMPoint } from "./part-024.ts";
import type { ExtendableEvent } from "./part-025.ts";
import type { HTMLElement } from "./part-028.ts";
import type { URL } from "./part-038.ts";
import type { MediaStream, MediaStreamTrack } from "./part-039.ts";
import type { CSSStyleSheetInit } from "./part-041.ts";
import type { ContactInfo, ContactProperty, ContactsSelectOptions, CookieChangeEventInit, CookieListItem } from "./part-042.ts";
import type { ExtendableCookieChangeEventInit } from "./part-043.ts";
import type { HTMLMediaStreamConstraints } from "./part-045.ts";
import type { MediaTrackConstraintSet } from "./part-047.ts";

export interface CookieChangeEvent extends Event {
	readonly changed: Iterable<CookieListItem>;
	readonly deleted: Iterable<CookieListItem>;
}

export interface CookieChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: CookieChangeEventInit): CookieChangeEvent;
	readonly prototype: CookieChangeEvent;
}

export interface ExtendableCookieChangeEvent extends ExtendableEvent {
	readonly changed: Iterable<CookieListItem>;
	readonly deleted: Iterable<CookieListItem>;
}

export interface ExtendableCookieChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: ExtendableCookieChangeEventInit): ExtendableCookieChangeEvent;
	readonly prototype: ExtendableCookieChangeEvent;
}

export interface OES_texture_half_float {

}

export interface OES_texture_half_floatConstructor extends Function {
	readonly prototype: OES_texture_half_float;
}

export interface MediaList {
	mediaText: string;
	readonly length: number;
	item(index: number): string | null;
	appendMedium(medium: string): void;
	deleteMedium(medium: string): void;
}

export interface MediaListConstructor extends Function {
	readonly prototype: MediaList;
}

export interface StyleSheet {
	readonly type: string;
	readonly href: string | null;
	readonly ownerNode: Element | ProcessingInstruction | null;
	readonly parentStyleSheet: CSSStyleSheet | null;
	readonly title: string | null;
	readonly media: MediaList;
	disabled: boolean;
}

export interface StyleSheetConstructor extends Function {
	readonly prototype: StyleSheet;
}

export interface CSSStyleSheet extends StyleSheet {
	readonly ownerRule: CSSRule | null;
	readonly cssRules: CSSRuleList;
	insertRule(rule: string, index?: number): number;
	deleteRule(index: number): void;
	replace(text: string | URL): Promise<CSSStyleSheet>;
	replaceSync(text: string | URL): void;
	readonly rules?: CSSRuleList;
	addRule?(selector?: string, style?: string, index?: number): number;
	removeRule?(index?: number): void;
}

export interface CSSStyleSheetConstructor extends Function {
	new (options?: CSSStyleSheetInit): CSSStyleSheet;
	readonly prototype: CSSStyleSheet;
}

export interface StyleSheetList {
	item(index: number): CSSStyleSheet | null;
	readonly length: number;
}

export interface StyleSheetListConstructor extends Function {
	readonly prototype: StyleSheetList;
}

export interface CSSRuleList {
	item(index: number): CSSRule | null;
	readonly length: number;
}

export interface CSSRuleListConstructor extends Function {
	readonly prototype: CSSRuleList;
}

export interface CSSRule {
	cssText: string;
	readonly parentRule: CSSRule | null;
	readonly parentStyleSheet: CSSStyleSheet | null;
	readonly type: number;
}

export interface CSSRuleConstructor extends Function {
	readonly prototype: CSSRule;
}

export interface CSSStyleRule extends CSSGroupingRule {
	selectorText: string;
	readonly style: CSSStyleDeclaration;
	readonly styleMap?: StylePropertyMap;
}

export interface CSSStyleRuleConstructor extends Function {
	readonly prototype: CSSStyleRule;
}

export interface CSSImportRule extends CSSRule {
	readonly href: string;
	readonly media: MediaList;
	readonly styleSheet: CSSStyleSheet | null;
	readonly layerName: string | null;
	readonly supportsText?: string | null;
}

export interface CSSImportRuleConstructor extends Function {
	readonly prototype: CSSImportRule;
}

export interface CSSGroupingRule extends CSSRule {
	readonly cssRules: CSSRuleList;
	insertRule(rule: string, index?: number): number;
	deleteRule(index: number): void;
}

export interface CSSGroupingRuleConstructor extends Function {
	readonly prototype: CSSGroupingRule;
}

export interface CSSPageDescriptors extends CSSStyleDeclaration {
	margin: string;
	marginTop: string;
	marginRight: string;
	marginBottom: string;
	marginLeft: string;
	"margin-top": string;
	"margin-right": string;
	"margin-bottom": string;
	"margin-left": string;
	size: string;
	pageOrientation?: string;
	"page-orientation"?: string;
}

export interface CSSPageDescriptorsConstructor extends Function {
	readonly prototype: CSSPageDescriptors;
}

export interface CSSPageRule extends CSSGroupingRule {
	selectorText: string;
	readonly style: CSSStyleDeclaration;
}

export interface CSSPageRuleConstructor extends Function {
	readonly prototype: CSSPageRule;
}

export interface CSSMarginRule extends CSSRule {
	readonly name: string;
	readonly style: CSSStyleDeclaration;
}

export interface CSSMarginRuleConstructor extends Function {
	readonly prototype: CSSMarginRule;
}

export interface CSSNamespaceRule extends CSSRule {
	readonly namespaceURI: string;
	readonly prefix: string;
}

export interface CSSNamespaceRuleConstructor extends Function {
	readonly prototype: CSSNamespaceRule;
}

export interface CSSStyleDeclaration {
	cssText: string;
	readonly length: number;
	item(index: number): string;
	getPropertyValue(property: string): string;
	getPropertyPriority(property: string): string;
	setProperty(property: string, value: string, priority?: string): void;
	removeProperty(property: string): string;
	readonly parentRule: CSSRule | null;
}

export interface CSSStyleDeclarationConstructor extends Function {
	readonly prototype: CSSStyleDeclaration;
}

export interface CSSStyleProperties extends CSSStyleDeclaration {
	cssFloat: string;
}

export interface CSSStylePropertiesConstructor extends Function {
	readonly prototype: CSSStyleProperties;
}

export interface EXT_color_buffer_half_float {

}

export interface EXT_color_buffer_half_floatConstructor extends Function {
	readonly prototype: EXT_color_buffer_half_float;
}

export interface SVGPathElement extends SVGGeometryElement {
	readonly pathLength: SVGAnimatedNumber;
	getTotalLength(): number;
	getPointAtLength(distance: number): DOMPoint;
}

export interface SVGPathElementConstructor extends Function {
	readonly prototype: SVGPathElement;
}

export interface ContactAddress {
	toJSON(): unknown;
	readonly city: string;
	readonly country: string;
	readonly dependentLocality: string;
	readonly organization: string;
	readonly phone: string;
	readonly postalCode: string;
	readonly recipient: string;
	readonly region: string;
	readonly sortingCode: string;
	readonly addressLine: Iterable<string>;
}

export interface ContactAddressConstructor extends Function {
	readonly prototype: ContactAddress;
}

export interface ContactsManager {
	getProperties(): Promise<Iterable<ContactProperty>>;
	select(properties: Iterable<ContactProperty>, options?: ContactsSelectOptions): Promise<Iterable<ContactInfo>>;
}

export interface ContactsManagerConstructor extends Function {
	readonly prototype: ContactsManager;
}

export interface MediaStreamTrackAudioStats {
	readonly latency: number;
	readonly averageLatency: number;
	readonly minimumLatency: number;
	readonly maximumLatency: number;
	resetLatency(): void;
	toJSON(): unknown;
}

export interface MediaStreamTrackAudioStatsConstructor extends Function {
	readonly prototype: MediaStreamTrackAudioStats;
}

export interface MediaStreamTrackVideoStats {
	readonly deliveredFrames: number;
	readonly discardedFrames: number;
	readonly totalFrames: number;
	toJSON(): unknown;
}

export interface MediaStreamTrackVideoStatsConstructor extends Function {
	readonly prototype: MediaStreamTrackVideoStats;
}

export interface HTMLCameraElement extends HTMLElement {
	readonly track: MediaStreamTrack | null;
	readonly error: DOMException | null;
	setConstraints(constraints?: MediaTrackConstraintSet): void;
	ontrack: unknown;
	onerror: unknown;
	oncancel: unknown;
}

export interface HTMLCameraElementConstructor extends Function {
	readonly prototype: HTMLCameraElement;
}

export interface HTMLMicrophoneElement extends HTMLElement {
	readonly track: MediaStreamTrack | null;
	readonly error: DOMException | null;
	setConstraints(constraints?: MediaTrackConstraintSet): void;
	ontrack: unknown;
	onerror: unknown;
	oncancel: unknown;
}

export interface HTMLMicrophoneElementConstructor extends Function {
	readonly prototype: HTMLMicrophoneElement;
}

export interface HTMLUserMediaElement extends HTMLElement {
	readonly stream: MediaStream | null;
	readonly error: DOMException | null;
	setConstraints(constraints?: HTMLMediaStreamConstraints): void;
	onstream: unknown;
	onerror: unknown;
	oncancel: unknown;
}

export interface HTMLUserMediaElementConstructor extends Function {
	readonly prototype: HTMLUserMediaElement;
}

export interface CSSFontFaceDescriptors extends CSSStyleDeclaration {
	src: string;
	fontFamily: string;
	"font-family": string;
	fontStyle: string;
	"font-style": string;
	fontWeight: string;
	"font-weight": string;
	fontStretch: string;
	"font-stretch": string;
	fontWidth?: string;
	"font-width"?: string;
	sizeAdjust: string;
	"size-adjust": string;
	unicodeRange: string;
	"unicode-range": string;
	fontFeatureSettings: string;
	"font-feature-settings": string;
	fontVariationSettings?: string;
	"font-variation-settings"?: string;
	fontDisplay: string;
	"font-display": string;
	fontLanguageOverride?: string;
	"font-language-override"?: string;
	ascentOverride?: string;
	"ascent-override"?: string;
	descentOverride?: string;
	"descent-override"?: string;
	lineGapOverride?: string;
	"line-gap-override"?: string;
}

export interface CSSFontFaceDescriptorsConstructor extends Function {
	readonly prototype: CSSFontFaceDescriptors;
}

export interface CSSFontFaceRule extends CSSRule {
	readonly style: CSSStyleDeclaration;
}

export interface CSSFontFaceRuleConstructor extends Function {
	readonly prototype: CSSFontFaceRule;
}

