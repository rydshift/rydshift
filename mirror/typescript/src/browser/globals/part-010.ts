// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSPseudoElement, StylePropertyMapReadOnly } from "./part-006.ts";
import type { CSSStyleSheet, ViewTransition } from "./part-007.ts";
import type { HTMLCollection, Node, NodeList } from "./part-008.ts";
import type { DocumentFragment, ShadowRoot } from "./part-009.ts";
import type { DOMRect } from "./part-013.ts";
import type { DOMRectList } from "./part-014.ts";
import type { HTMLSlotElement } from "./part-018.ts";
import type { CustomElementRegistry } from "./part-019.ts";
import type { TrustedHTML, TrustedScript, TrustedScriptURL } from "./part-029.ts";
import type { Animation } from "./part-030.ts";
import type { AriaNotificationOptions } from "./part-040.ts";
import type { CheckVisibilityOptions } from "./part-041.ts";
import type { FullscreenOptions } from "./part-043.ts";
import type { GetAnimationsOptions, GetHTMLOptions } from "./part-045.ts";
import type { KeyframeAnimationOptions } from "./part-046.ts";
import type { PointerLockOptions } from "./part-050.ts";
import type { ScrollIntoViewOptions, ScrollToOptions } from "./part-052.ts";
import type { SetHTMLOptions, SetHTMLUnsafeOptions, ShadowRootInit, StartViewTransitionOptions, StaticRangeInit } from "./part-053.ts";

export interface Element extends Node {
	readonly namespaceURI: string | null;
	readonly prefix: string | null;
	readonly localName: string;
	readonly tagName: string;
	id: string;
	className: string;
	readonly classList: DOMTokenList;
	slot: string;
	hasAttributes(): boolean;
	readonly attributes: NamedNodeMap;
	getAttributeNames(): Iterable<string>;
	getAttribute(qualifiedName: string): string | null;
	getAttributeNS(namespace: string | null, localName: string): string | null;
	setAttribute(qualifiedName: string, value: TrustedHTML | TrustedScript | TrustedScriptURL | string): void;
	setAttributeNS(namespace: string | null, qualifiedName: string, value: TrustedHTML | TrustedScript | TrustedScriptURL | string): void;
	removeAttribute(qualifiedName: string): void;
	removeAttributeNS(namespace: string | null, localName: string): void;
	toggleAttribute(qualifiedName: string, force?: boolean): boolean;
	hasAttribute(qualifiedName: string): boolean;
	hasAttributeNS(namespace: string | null, localName: string): boolean;
	getAttributeNode(qualifiedName: string): Attr | null;
	getAttributeNodeNS(namespace: string | null, localName: string): Attr | null;
	setAttributeNode(attr: Attr): Attr | null;
	setAttributeNodeNS(attr: Attr): Attr | null;
	removeAttributeNode(attr: Attr): Attr;
	attachShadow(init: ShadowRootInit): ShadowRoot;
	readonly shadowRoot: ShadowRoot | null;
	readonly customElementRegistry?: CustomElementRegistry | null;
	closest(selectors: string): Element | null;
	matches(selectors: string): boolean;
	getElementsByTagName(qualifiedName: string): HTMLCollection;
	getElementsByTagNameNS(namespace: string | null, localName: string): HTMLCollection;
	getElementsByClassName(classNames: string): HTMLCollection;
	insertAdjacentElement(where: string, element: Element): Element | null;
	insertAdjacentText(where: string, data: string): void;
	pseudo?(type: string): CSSPseudoElement | null;
	readonly part: DOMTokenList;
	computedStyleMap?(): StylePropertyMapReadOnly;
	startViewTransition?(callbackOptions?: Function | StartViewTransitionOptions): ViewTransition;
	readonly activeViewTransition?: ViewTransition | null;
	getClientRects(): DOMRectList;
	getBoundingClientRect(): DOMRect;
	checkVisibility(options?: CheckVisibilityOptions): boolean;
	scrollIntoView(arg?: boolean | ScrollIntoViewOptions): Promise<void> | void;
	scroll(options?: ScrollToOptions): Promise<void> | void;
	scroll(x: number, y: number): Promise<void> | void;
	scrollTo(options?: ScrollToOptions): Promise<void> | void;
	scrollTo(x: number, y: number): Promise<void> | void;
	scrollBy(options?: ScrollToOptions): Promise<void> | void;
	scrollBy(x: number, y: number): Promise<void> | void;
	scrollTop: number;
	scrollLeft: number;
	readonly scrollWidth: number;
	readonly scrollHeight: number;
	readonly clientTop: number;
	readonly clientLeft: number;
	readonly clientWidth: number;
	readonly clientHeight: number;
	readonly currentCSSZoom?: number;
	elementTiming?: string;
	requestFullscreen?(options?: FullscreenOptions): Promise<void> | void;
	onfullscreenchange?: unknown;
	onfullscreenerror?: unknown;
	setHTML?(html: string, options?: SetHTMLOptions): void;
	setHTMLUnsafe?(html: TrustedHTML | string, options?: SetHTMLUnsafeOptions): void;
	getHTML?(options?: GetHTMLOptions): string;
	innerHTML: TrustedHTML | string;
	outerHTML: TrustedHTML | string;
	insertAdjacentHTML(position: string, string: TrustedHTML | string): void;
	setPointerCapture(pointerId: number): void;
	releasePointerCapture(pointerId: number): void;
	hasPointerCapture(pointerId: number): boolean;
	requestPointerLock?(options?: PointerLockOptions): Promise<void>;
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
	readonly previousElementSibling: Element | null;
	readonly nextElementSibling: Element | null;
	before(...nodes: (Node | string)[]): void;
	after(...nodes: (Node | string)[]): void;
	replaceWith(...nodes: (Node | string)[]): void;
	remove(): void;
	readonly assignedSlot: HTMLSlotElement | null;
	role: string | null;
	ariaActiveDescendantElement?: Element | null;
	ariaAtomic: string | null;
	ariaAutoComplete: string | null;
	ariaBrailleLabel?: string | null;
	ariaBrailleRoleDescription?: string | null;
	ariaBusy: string | null;
	ariaChecked: string | null;
	ariaColCount: string | null;
	ariaColIndex: string | null;
	ariaColIndexText?: string | null;
	ariaColSpan: string | null;
	ariaControlsElements?: Iterable<Element> | null;
	ariaCurrent: string | null;
	ariaDescribedByElements?: Iterable<Element> | null;
	ariaDescription: string | null;
	ariaDetailsElements?: Iterable<Element> | null;
	ariaDisabled: string | null;
	ariaErrorMessageElements?: Iterable<Element> | null;
	ariaExpanded: string | null;
	ariaFlowToElements?: Iterable<Element> | null;
	ariaHasPopup: string | null;
	ariaHidden: string | null;
	ariaInvalid: string | null;
	ariaKeyShortcuts: string | null;
	ariaLabel: string | null;
	ariaLabelledByElements?: Iterable<Element> | null;
	ariaLevel: string | null;
	ariaLive: string | null;
	ariaModal: string | null;
	ariaMultiLine: string | null;
	ariaMultiSelectable: string | null;
	ariaOrientation: string | null;
	ariaOwnsElements?: Iterable<Element> | null;
	ariaPlaceholder: string | null;
	ariaPosInSet: string | null;
	ariaPressed: string | null;
	ariaReadOnly: string | null;
	ariaRelevant: string | null;
	ariaRequired: string | null;
	ariaRoleDescription: string | null;
	ariaRowCount: string | null;
	ariaRowIndex: string | null;
	ariaRowIndexText?: string | null;
	ariaRowSpan: string | null;
	ariaSelected: string | null;
	ariaSetSize: string | null;
	ariaSort: string | null;
	ariaValueMax: string | null;
	ariaValueMin: string | null;
	ariaValueNow: string | null;
	ariaValueText: string | null;
	ariaNotify?(announcement: string, options?: AriaNotificationOptions): void;
	animate(keyframes: unknown, options?: number | KeyframeAnimationOptions): Animation;
	getAnimations(options?: GetAnimationsOptions): Iterable<Animation>;
}

export interface ElementConstructor extends Function {
	readonly prototype: Element;
}

export interface NamedNodeMap {
	readonly length: number;
	item(index: number): Attr | null;
	getNamedItem(qualifiedName: string): Attr | null;
	getNamedItemNS(namespace: string | null, localName: string): Attr | null;
	setNamedItem(attr: Attr): Attr | null;
	setNamedItemNS(attr: Attr): Attr | null;
	removeNamedItem(qualifiedName: string): Attr;
	removeNamedItemNS(namespace: string | null, localName: string): Attr;
}

export interface NamedNodeMapConstructor extends Function {
	readonly prototype: NamedNodeMap;
}

export interface Attr extends Node {
	readonly namespaceURI: string | null;
	readonly prefix: string | null;
	readonly localName: string;
	readonly name: string;
	value: string;
	readonly ownerElement: Element | null;
	readonly specified: boolean;
}

export interface AttrConstructor extends Function {
	readonly prototype: Attr;
}

export interface CharacterData extends Node {
	data: string;
	readonly length: number;
	substringData(offset: number, count: number): string;
	appendData(data: string): void;
	insertData(offset: number, data: string): void;
	deleteData(offset: number, count: number): void;
	replaceData(offset: number, count: number, data: string): void;
	readonly previousElementSibling: Element | null;
	readonly nextElementSibling: Element | null;
	before(...nodes: (Node | string)[]): void;
	after(...nodes: (Node | string)[]): void;
	replaceWith(...nodes: (Node | string)[]): void;
	remove(): void;
}

export interface CharacterDataConstructor extends Function {
	readonly prototype: CharacterData;
}

export interface Text extends CharacterData {
	splitText(offset: number): Text;
	readonly wholeText: string;
	readonly assignedSlot: HTMLSlotElement | null;
}

export interface TextConstructor extends Function {
	new (data?: string): Text;
	readonly prototype: Text;
}

export interface CDATASection extends Text {

}

export interface CDATASectionConstructor extends Function {
	readonly prototype: CDATASection;
}

export interface ProcessingInstruction extends CharacterData {
	readonly target: string;
	hasAttributes?(): boolean;
	getAttributeNames?(): Iterable<string>;
	getAttribute?(name: string): string | null;
	setAttribute?(name: string, value: string): void;
	removeAttribute?(name: string): void;
	toggleAttribute?(name: string, force?: boolean): boolean;
	hasAttribute?(name: string): boolean;
	readonly sheet: CSSStyleSheet | null;
}

export interface ProcessingInstructionConstructor extends Function {
	readonly prototype: ProcessingInstruction;
}

export interface Comment extends CharacterData {

}

export interface CommentConstructor extends Function {
	new (data?: string): Comment;
	readonly prototype: Comment;
}

export interface AbstractRange {
	readonly startContainer: Node;
	readonly startOffset: number;
	readonly endContainer: Node;
	readonly endOffset: number;
	readonly collapsed: boolean;
}

export interface AbstractRangeConstructor extends Function {
	readonly prototype: AbstractRange;
}

export interface StaticRange extends AbstractRange {

}

export interface StaticRangeConstructor extends Function {
	new (init: StaticRangeInit): StaticRange;
	readonly prototype: StaticRange;
}

export interface Range extends AbstractRange {
	readonly commonAncestorContainer: Node;
	setStart(node: Node, offset: number): void;
	setEnd(node: Node, offset: number): void;
	setStartBefore(node: Node): void;
	setStartAfter(node: Node): void;
	setEndBefore(node: Node): void;
	setEndAfter(node: Node): void;
	collapse(toStart?: boolean): void;
	selectNode(node: Node): void;
	selectNodeContents(node: Node): void;
	compareBoundaryPoints(how: number, sourceRange: Range): number;
	deleteContents(): void;
	extractContents(): DocumentFragment;
	cloneContents(): DocumentFragment;
	insertNode(node: Node): void;
	surroundContents(newParent: Node): void;
	cloneRange(): Range;
	detach(): void;
	isPointInRange(node: Node, offset: number): boolean;
	comparePoint(node: Node, offset: number): number;
	intersectsNode(node: Node): boolean;
	getClientRects(): DOMRectList;
	getBoundingClientRect(): DOMRect;
	createContextualFragment(string: TrustedHTML | string): DocumentFragment;
}

export interface RangeConstructor extends Function {
	new (): Range;
	readonly prototype: Range;
}

export interface NodeIterator {
	readonly root: Node;
	readonly referenceNode: Node;
	readonly pointerBeforeReferenceNode: boolean;
	readonly whatToShow: number;
	readonly filter: unknown;
	nextNode(): Node | null;
	previousNode(): Node | null;
	detach(): void;
}

export interface NodeIteratorConstructor extends Function {
	readonly prototype: NodeIterator;
}

export interface TreeWalker {
	readonly root: Node;
	readonly whatToShow: number;
	readonly filter: unknown;
	currentNode: Node;
	parentNode(): Node | null;
	firstChild(): Node | null;
	lastChild(): Node | null;
	previousSibling(): Node | null;
	nextSibling(): Node | null;
	previousNode(): Node | null;
	nextNode(): Node | null;
}

export interface TreeWalkerConstructor extends Function {
	readonly prototype: TreeWalker;
}

export interface DOMTokenList {
	readonly length: number;
	item(index: number): string | null;
	contains(token: string): boolean;
	add(...tokens: string[]): void;
	remove(...tokens: string[]): void;
	toggle(token: string, force?: boolean): boolean;
	replace(token: string, newToken: string): boolean;
	supports(token: string): boolean;
	value: string;
	values(): IterableIterator<string>;
}

export interface DOMTokenListConstructor extends Function {
	readonly prototype: DOMTokenList;
}

export interface XPathResult {
	readonly resultType: number;
	readonly numberValue: number;
	readonly stringValue: string;
	readonly booleanValue: boolean;
	readonly singleNodeValue: Node | null;
	readonly invalidIteratorState: boolean;
	readonly snapshotLength: number;
	iterateNext(): Node | null;
	snapshotItem(index: number): Node | null;
}

export interface XPathResultConstructor extends Function {
	readonly prototype: XPathResult;
}

export interface XPathExpression {
	evaluate(contextNode: Node, type?: number, result?: XPathResult | null): XPathResult;
}

export interface XPathExpressionConstructor extends Function {
	readonly prototype: XPathExpression;
}

export interface XPathEvaluator {
	createExpression(expression: string, resolver?: Function | { lookupNamespaceURI(...args: never[]): unknown } | null): XPathExpression;
	createNSResolver(nodeResolver: Node): Node;
	evaluate(expression: string, contextNode: Node, resolver?: Function | { lookupNamespaceURI(...args: never[]): unknown } | null, type?: number, result?: XPathResult | null): XPathResult;
}

export interface XPathEvaluatorConstructor extends Function {
	new (): XPathEvaluator;
	readonly prototype: XPathEvaluator;
}

