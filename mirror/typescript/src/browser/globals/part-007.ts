// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSKeywordValue, CSSNumericValue, CSSStyleValue, CSSTransformComponent, StylePropertyMap } from "./part-006.ts";
import type { Event, EventTarget, Node } from "./part-008.ts";
import type { Element, ProcessingInstruction } from "./part-010.ts";
import type { DOMRect } from "./part-013.ts";
import type { DOMMatrix, DOMMatrixReadOnly } from "./part-014.ts";
import type { ScreenOrientation } from "./part-027.ts";
import type { URL } from "./part-029.ts";
import type { CSSMatrixComponentOptions, CSSStyleSheetInit } from "./part-041.ts";
import type { MediaQueryListEventInit } from "./part-047.ts";

export interface CSSRotate extends CSSTransformComponent {
	x: number | CSSNumericValue;
	y: number | CSSNumericValue;
	z: number | CSSNumericValue;
	angle: CSSNumericValue;
}

export interface CSSRotateConstructor extends Function {
	new (angle: CSSNumericValue): CSSRotate;
	new (x: number | CSSNumericValue, y: number | CSSNumericValue, z: number | CSSNumericValue, angle: CSSNumericValue): CSSRotate;
	readonly prototype: CSSRotate;
}

export interface CSSScale extends CSSTransformComponent {
	x: number | CSSNumericValue;
	y: number | CSSNumericValue;
	z: number | CSSNumericValue;
}

export interface CSSScaleConstructor extends Function {
	new (x: number | CSSNumericValue, y: number | CSSNumericValue, z?: number | CSSNumericValue): CSSScale;
	readonly prototype: CSSScale;
}

export interface CSSSkew extends CSSTransformComponent {
	ax: CSSNumericValue;
	ay: CSSNumericValue;
}

export interface CSSSkewConstructor extends Function {
	new (ax: CSSNumericValue, ay: CSSNumericValue): CSSSkew;
	readonly prototype: CSSSkew;
}

export interface CSSSkewX extends CSSTransformComponent {
	ax: CSSNumericValue;
}

export interface CSSSkewXConstructor extends Function {
	new (ax: CSSNumericValue): CSSSkewX;
	readonly prototype: CSSSkewX;
}

export interface CSSSkewY extends CSSTransformComponent {
	ay: CSSNumericValue;
}

export interface CSSSkewYConstructor extends Function {
	new (ay: CSSNumericValue): CSSSkewY;
	readonly prototype: CSSSkewY;
}

export interface CSSPerspective extends CSSTransformComponent {
	length: CSSNumericValue | string | CSSKeywordValue;
}

export interface CSSPerspectiveConstructor extends Function {
	new (length: CSSNumericValue | string | CSSKeywordValue): CSSPerspective;
	readonly prototype: CSSPerspective;
}

export interface CSSMatrixComponent extends CSSTransformComponent {
	matrix: DOMMatrix;
}

export interface CSSMatrixComponentConstructor extends Function {
	new (matrix: DOMMatrixReadOnly, options?: CSSMatrixComponentOptions): CSSMatrixComponent;
	readonly prototype: CSSMatrixComponent;
}

export interface CSSImageValue extends CSSStyleValue {

}

export interface CSSImageValueConstructor extends Function {
	readonly prototype: CSSImageValue;
}

export interface ViewTransition {
	readonly updateCallbackDone: Promise<void>;
	readonly ready: Promise<void>;
	readonly finished: Promise<void>;
	skipTransition(): void;
	readonly types?: ViewTransitionTypeSet;
	readonly transitionRoot?: Element;
}

export interface ViewTransitionConstructor extends Function {
	readonly prototype: ViewTransition;
}

export interface ViewTransitionTypeSet {
	readonly size: number;
	has(value: string): boolean;
	values(): IterableIterator<string>;
	add(value: string): ViewTransitionTypeSet;
	delete(value: string): boolean;
	clear(): void;
}

export interface ViewTransitionTypeSetConstructor extends Function {
	readonly prototype: ViewTransitionTypeSet;
}

export interface CSSViewTransitionRule extends CSSRule {
	readonly navigation: string;
	readonly types: Iterable<string>;
}

export interface CSSViewTransitionRuleConstructor extends Function {
	readonly prototype: CSSViewTransitionRule;
}

export interface Viewport {
	readonly segments: Iterable<DOMRect> | null;
}

export interface ViewportConstructor extends Function {
	readonly prototype: Viewport;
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

export interface MediaQueryList extends EventTarget {
	readonly media: string;
	readonly matches: boolean;
	addListener(callback: Function | { handleEvent(...args: never[]): unknown } | null): void;
	removeListener(callback: Function | { handleEvent(...args: never[]): unknown } | null): void;
	onchange: unknown;
}

export interface MediaQueryListConstructor extends Function {
	readonly prototype: MediaQueryList;
}

export interface MediaQueryListEvent extends Event {
	readonly media: string;
	readonly matches: boolean;
}

export interface MediaQueryListEventConstructor extends Function {
	new (type: string, eventInitDict?: MediaQueryListEventInit): MediaQueryListEvent;
	readonly prototype: MediaQueryListEvent;
}

export interface Screen {
	readonly availWidth: number;
	readonly availHeight: number;
	readonly width: number;
	readonly height: number;
	readonly colorDepth: number;
	readonly pixelDepth: number;
	readonly orientation: ScreenOrientation;
	readonly isExtended?: boolean;
	onchange?: unknown;
}

export interface ScreenConstructor extends Function {
	readonly prototype: Screen;
}

export interface CaretPosition {
	readonly offsetNode: Node;
	readonly offset: number;
	getClientRect?(): DOMRect | null;
}

export interface CaretPositionConstructor extends Function {
	readonly prototype: CaretPosition;
}

export interface VisualViewport extends EventTarget {
	readonly offsetLeft: number;
	readonly offsetTop: number;
	readonly pageLeft: number;
	readonly pageTop: number;
	readonly width: number;
	readonly height: number;
	readonly scale: number;
	onresize: unknown;
	onscroll: unknown;
	onscrollend?: unknown;
}

export interface VisualViewportConstructor extends Function {
	readonly prototype: VisualViewport;
}

