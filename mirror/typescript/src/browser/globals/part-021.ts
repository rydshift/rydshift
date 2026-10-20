// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream } from "./part-003.ts";
import type { Document } from "./part-022.ts";
import type { Element } from "./part-023.ts";
import type { Observable } from "./part-026.ts";
import type { AddEventListenerOptions } from "./part-039.ts";
import type { Availability } from "./part-040.ts";
import type { ColorSelectionOptions, ColorSelectionResult, ConnectionType } from "./part-041.ts";
import type { CustomEventInit } from "./part-042.ts";
import type { EffectiveConnectionType, EventInit, EventListenerOptions } from "./part-043.ts";
import type { GetRootNodeOptions } from "./part-045.ts";
import type { InputDeviceCapabilitiesInit, LanguageModelAppendOptions, LanguageModelCloneOptions, LanguageModelCreateCoreOptions, LanguageModelCreateOptions, LanguageModelMessage, LanguageModelPromptOptions } from "./part-046.ts";
import type { MutationObserverInit } from "./part-048.ts";
import type { ObservableEventListenerOptions } from "./part-049.ts";

export interface NetworkInformation extends EventTarget {
	readonly type?: ConnectionType;
	readonly effectiveType: EffectiveConnectionType;
	readonly downlinkMax?: number;
	readonly downlink: number;
	readonly rtt: number;
	onchange: unknown;
	readonly saveData?: boolean;
}

export interface NetworkInformationConstructor extends Function {
	readonly prototype: NetworkInformation;
}

export interface OES_texture_float_linear {

}

export interface OES_texture_float_linearConstructor extends Function {
	readonly prototype: OES_texture_float_linear;
}

export interface KeyboardLayoutMap {
	readonly size: number;
	get(key: string): string | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<string>;
}

export interface KeyboardLayoutMapConstructor extends Function {
	readonly prototype: KeyboardLayoutMap;
}

export interface EyeDropper {
	open(options?: ColorSelectionOptions): Promise<ColorSelectionResult>;
}

export interface EyeDropperConstructor extends Function {
	new (): EyeDropper;
	readonly prototype: EyeDropper;
}

export interface InputDeviceCapabilities {
	readonly firesTouchEvents: boolean;
}

export interface InputDeviceCapabilitiesConstructor extends Function {
	new (deviceInitDict?: InputDeviceCapabilitiesInit): InputDeviceCapabilities;
	readonly prototype: InputDeviceCapabilities;
}

export interface LanguageModel extends EventTarget {
	prompt(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelPromptOptions): Promise<string>;
	promptStreaming(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelPromptOptions): ReadableStream;
	append(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelAppendOptions): Promise<void>;
	measureContextUsage(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelPromptOptions): Promise<number>;
	readonly contextUsage: number;
	readonly contextWindow: number;
	oncontextoverflow: unknown;
	clone(options?: LanguageModelCloneOptions): Promise<LanguageModel>;
	destroy(): void;
}

export interface LanguageModelConstructor extends Function {
	readonly prototype: LanguageModel;
	create(options?: LanguageModelCreateOptions): Promise<LanguageModel>;
	availability(options?: LanguageModelCreateCoreOptions): Promise<Availability>;
}

export interface Event {
	readonly type: string;
	readonly target: EventTarget | null;
	readonly srcElement?: EventTarget | null;
	readonly currentTarget: EventTarget | null;
	composedPath(): Iterable<EventTarget>;
	readonly eventPhase: number;
	stopPropagation(): void;
	cancelBubble?: boolean;
	stopImmediatePropagation(): void;
	readonly bubbles: boolean;
	readonly cancelable: boolean;
	returnValue?: boolean;
	preventDefault(): void;
	readonly defaultPrevented: boolean;
	readonly composed: boolean;
	readonly isTrusted: boolean;
	readonly timeStamp: number;
	initEvent?(type: string, bubbles?: boolean, cancelable?: boolean): void;
}

export interface EventConstructor extends Function {
	new (type: string, eventInitDict?: EventInit): Event;
	readonly prototype: Event;
}

export interface CustomEvent extends Event {
	readonly detail: unknown;
	initCustomEvent(type: string, bubbles?: boolean, cancelable?: boolean, detail?: unknown): void;
}

export interface CustomEventConstructor extends Function {
	new (type: string, eventInitDict?: CustomEventInit): CustomEvent;
	readonly prototype: CustomEvent;
}

export interface EventTarget {
	addEventListener(type: string, callback: Function | { handleEvent(...args: never[]): unknown } | null, options?: AddEventListenerOptions | boolean): void;
	removeEventListener(type: string, callback: Function | { handleEvent(...args: never[]): unknown } | null, options?: EventListenerOptions | boolean): void;
	dispatchEvent(event: Event): boolean;
	when?(type: string, options?: ObservableEventListenerOptions): Observable;
}

export interface EventTargetConstructor extends Function {
	new (): EventTarget;
	readonly prototype: EventTarget;
}

export interface AbortController {
	readonly signal: AbortSignal;
	abort(reason?: unknown): void;
}

export interface AbortControllerConstructor extends Function {
	new (): AbortController;
	readonly prototype: AbortController;
}

export interface AbortSignal extends EventTarget {
	readonly aborted: boolean;
	readonly reason: unknown;
	throwIfAborted(): void;
	onabort: unknown;
}

export interface AbortSignalConstructor extends Function {
	readonly prototype: AbortSignal;
	abort(reason?: unknown): AbortSignal;
	timeout?(milliseconds: number): AbortSignal;
	any(signals: Iterable<AbortSignal>): AbortSignal;
}

export interface NodeList {
	item(index: number): Node | null;
	readonly length: number;
	values(): IterableIterator<Node>;
}

export interface NodeListConstructor extends Function {
	readonly prototype: NodeList;
}

export interface HTMLCollection {
	readonly length: number;
	item(index: number): Element | null;
	namedItem(name: string): Element | null;
}

export interface HTMLCollectionConstructor extends Function {
	readonly prototype: HTMLCollection;
}

export interface MutationObserver {
	observe(target: Node, options?: MutationObserverInit): void;
	disconnect(): void;
	takeRecords(): Iterable<MutationRecord>;
}

export interface MutationObserverConstructor extends Function {
	new (callback: Function): MutationObserver;
	readonly prototype: MutationObserver;
}

export interface MutationRecord {
	readonly type: string;
	readonly target: Node;
	readonly addedNodes: NodeList;
	readonly removedNodes: NodeList;
	readonly previousSibling: Node | null;
	readonly nextSibling: Node | null;
	readonly attributeName: string | null;
	readonly attributeNamespace: string | null;
	readonly oldValue: string | null;
}

export interface MutationRecordConstructor extends Function {
	readonly prototype: MutationRecord;
}

export interface Node extends EventTarget {
	readonly nodeType: number;
	readonly nodeName: string;
	readonly baseURI: string;
	readonly isConnected: boolean;
	readonly ownerDocument: Document | null;
	getRootNode(options?: GetRootNodeOptions): Node;
	readonly parentNode: Node | null;
	readonly parentElement: Element | null;
	hasChildNodes(): boolean;
	readonly childNodes: NodeList;
	readonly firstChild: Node | null;
	readonly lastChild: Node | null;
	readonly previousSibling: Node | null;
	readonly nextSibling: Node | null;
	nodeValue: string | null;
	textContent: string | null;
	normalize(): void;
	cloneNode(subtree?: boolean): Node;
	isEqualNode(otherNode: Node | null): boolean;
	isSameNode(otherNode: Node | null): boolean;
	compareDocumentPosition(other: Node): number;
	contains(other: Node | null): boolean;
	lookupPrefix(namespace: string | null): string | null;
	lookupNamespaceURI(prefix: string | null): string | null;
	isDefaultNamespace(namespace: string | null): boolean;
	insertBefore(node: Node, child: Node | null): Node;
	appendChild(node: Node): Node;
	replaceChild(node: Node, child: Node): Node;
	removeChild(child: Node): Node;
}

export interface NodeConstructor extends Function {
	readonly prototype: Node;
}

