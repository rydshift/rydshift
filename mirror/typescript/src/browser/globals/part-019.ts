// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { File, FileList } from "./part-000.ts";
import type { Event, EventTarget, Node, NodeList } from "./part-008.ts";
import type { ShadowRoot } from "./part-009.ts";
import type { Element } from "./part-010.ts";
import type { FileSystemEntry } from "./part-011.ts";
import type { FileSystemHandle } from "./part-013.ts";
import type { HTMLElement } from "./part-014.ts";
import type { HTMLFormElement } from "./part-017.ts";
import type { ValidityState } from "./part-018.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { MouseEvent } from "./part-026.ts";
import type { URL } from "./part-029.ts";
import type { FormData } from "./part-039.ts";
import type { CloseWatcherOptions, CommandEventInit } from "./part-041.ts";
import type { DragEventInit, ElementDefinitionOptions } from "./part-043.ts";
import type { ToggleEventInit } from "./part-053.ts";
import type { ValidityStateFlags } from "./part-054.ts";

export interface CustomElementRegistry {
	define(name: string, constructor: unknown, options?: ElementDefinitionOptions): void;
	get?(name: string): unknown;
	getName?(constructor: unknown): string | null;
	whenDefined(name: string): Promise<unknown>;
	upgrade(root: Node): void;
	initialize?(root: Node): void;
}

export interface CustomElementRegistryConstructor extends Function {
	new (): CustomElementRegistry;
	readonly prototype: CustomElementRegistry;
}

export interface ElementInternals {
	readonly shadowRoot: ShadowRoot | null;
	setFormValue(value: File | string | URL | FormData | null, state?: File | string | URL | FormData | null): void;
	readonly form: HTMLFormElement | null;
	setValidity(flags?: ValidityStateFlags, message?: string, anchor?: HTMLElement): void;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	readonly labels: NodeList;
	readonly states?: CustomStateSet;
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
	ariaDescription?: string | null;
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
}

export interface ElementInternalsConstructor extends Function {
	readonly prototype: ElementInternals;
}

export interface CustomStateSet {
	readonly size: number;
	has(value: string): boolean;
	values(): IterableIterator<string>;
	add(value: string): CustomStateSet;
	delete(value: string): boolean;
	clear(): void;
}

export interface CustomStateSetConstructor extends Function {
	readonly prototype: CustomStateSet;
}

export interface VisibilityStateEntry extends PerformanceEntry {
	readonly name: string;
	readonly entryType: string;
	readonly startTime: number;
	readonly duration: number;
}

export interface VisibilityStateEntryConstructor extends Function {
	readonly prototype: VisibilityStateEntry;
}

export interface UserActivation {
	readonly hasBeenActive: boolean;
	readonly isActive: boolean;
}

export interface UserActivationConstructor extends Function {
	readonly prototype: UserActivation;
}

export interface ToggleEvent extends Event {
	readonly oldState: string;
	readonly newState: string;
	readonly source?: Element | null;
}

export interface ToggleEventConstructor extends Function {
	new (type: string, eventInitDict?: ToggleEventInit): ToggleEvent;
	readonly prototype: ToggleEvent;
}

export interface CommandEvent extends Event {
	readonly source: Element | null;
	readonly command: string;
}

export interface CommandEventConstructor extends Function {
	new (type: string, eventInitDict?: CommandEventInit): CommandEvent;
	readonly prototype: CommandEvent;
}

export interface CloseWatcher extends EventTarget {
	requestClose(): void;
	close(): void;
	destroy(): void;
	oncancel: unknown;
	onclose: unknown;
}

export interface CloseWatcherConstructor extends Function {
	new (options?: CloseWatcherOptions): CloseWatcher;
	readonly prototype: CloseWatcher;
}

export interface DataTransfer {
	dropEffect: string;
	effectAllowed: string;
	readonly items: DataTransferItemList;
	setDragImage(image: Element, x: number, y: number): void;
	readonly types: Iterable<string>;
	getData(format: string): string;
	setData(format: string, data: string): void;
	clearData(format?: string): void;
	readonly files: FileList;
}

export interface DataTransferConstructor extends Function {
	new (): DataTransfer;
	readonly prototype: DataTransfer;
}

export interface DataTransferItemList {
	readonly length: number;
	add(data: string, type: string): DataTransferItem | null;
	add(data: File): DataTransferItem | null;
	remove(index: number): void;
	clear(): void;
}

export interface DataTransferItemListConstructor extends Function {
	readonly prototype: DataTransferItemList;
}

export interface DataTransferItem {
	readonly kind: string;
	readonly type: string;
	getAsString(callback: Function | null): void;
	getAsFile(): File | null;
	webkitGetAsEntry?(): FileSystemEntry | null;
	getAsFileSystemHandle?(): Promise<FileSystemHandle | null>;
}

export interface DataTransferItemConstructor extends Function {
	readonly prototype: DataTransferItem;
}

export interface DragEvent extends MouseEvent {
	readonly dataTransfer: DataTransfer | null;
}

export interface DragEventConstructor extends Function {
	new (type: string, eventInitDict?: DragEventInit): DragEvent;
	readonly prototype: DragEvent;
}

export interface Origin {
	readonly opaque: boolean;
	isSameOrigin(other: Origin): boolean;
	isSameSite(other: Origin): boolean;
}

export interface OriginConstructor extends Function {
	new (): Origin;
	readonly prototype: Origin;
	from(value: unknown): Origin;
}

