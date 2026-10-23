// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Credential } from "./part-004.ts";
import type { Document } from "./part-009.ts";
import type { Element } from "./part-010.ts";
import type { TextTrackCue } from "./part-016.ts";
import type { Window } from "./part-020.ts";
import type { Observable } from "./part-025.ts";
import type { AddEventListenerOptions } from "./part-039.ts";
import type { CustomEventInit, DevicePostureType, DocumentPictureInPictureEventInit, DocumentPictureInPictureOptions } from "./part-042.ts";
import type { EventInit, EventListenerOptions } from "./part-043.ts";
import type { GetRootNodeOptions } from "./part-045.ts";
import type { MutationObserverInit } from "./part-048.ts";
import type { ObservableEventListenerOptions } from "./part-049.ts";

export interface DataCue extends TextTrackCue {
	value: unknown;
	readonly type: string;
}

export interface DataCueConstructor extends Function {
	new (startTime: number, endTime: number, value: unknown, type?: string): DataCue;
	readonly prototype: DataCue;
}

export interface DevicePosture extends EventTarget {
	readonly type: DevicePostureType;
	onchange: unknown;
}

export interface DevicePostureConstructor extends Function {
	readonly prototype: DevicePosture;
}

export interface DigitalCredential extends Credential {
	toJSON(): unknown;
	readonly protocol: unknown;
	readonly data: unknown;
}

export interface DigitalCredentialConstructor extends Function {
	readonly prototype: DigitalCredential;
	userAgentAllowsProtocol(protocol: string): boolean;
}

export interface DocumentPictureInPicture extends EventTarget {
	requestWindow(options?: DocumentPictureInPictureOptions): Promise<Window>;
	readonly window: Window;
	onenter: unknown;
}

export interface DocumentPictureInPictureConstructor extends Function {
	readonly prototype: DocumentPictureInPicture;
}

export interface DocumentPictureInPictureEvent extends Event {
	readonly window: Window;
}

export interface DocumentPictureInPictureEventConstructor extends Function {
	new (type: string, eventInitDict: DocumentPictureInPictureEventInit): DocumentPictureInPictureEvent;
	readonly prototype: DocumentPictureInPictureEvent;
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

