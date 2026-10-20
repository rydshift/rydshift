// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { FileSystemEntry } from "./part-007.ts";
import type { SourceBuffer } from "./part-012.ts";
import type { FileList } from "./part-016.ts";
import type { Event, EventTarget, HTMLCollection, NodeList } from "./part-021.ts";
import type { DOMTokenList, Element } from "./part-023.ts";
import type { HTMLFormControlsCollection } from "./part-027.ts";
import type { HTMLElement, HTMLOptionsCollection } from "./part-028.ts";
import type { AudioTrack, VideoTrack } from "./part-029.ts";
import type { HTMLOptGroupElement, HTMLOptionElement, ValidityState } from "./part-031.ts";
import type { SelectionMode } from "./part-052.ts";
import type { TextTrackKind, TextTrackMode, TrackEventInit } from "./part-053.ts";

export interface TextTrack extends EventTarget {
	readonly kind: TextTrackKind;
	readonly label: string;
	readonly language: string;
	readonly id: string;
	readonly inBandMetadataTrackDispatchType?: string;
	mode: TextTrackMode;
	readonly cues: TextTrackCueList | null;
	readonly activeCues: TextTrackCueList | null;
	addCue(cue: TextTrackCue): void;
	removeCue(cue: TextTrackCue): void;
	oncuechange: unknown;
	readonly sourceBuffer?: SourceBuffer | null;
}

export interface TextTrackConstructor extends Function {
	readonly prototype: TextTrack;
}

export interface TextTrackCueList {
	readonly length: number;
	getCueById(id: string): TextTrackCue | null;
}

export interface TextTrackCueListConstructor extends Function {
	readonly prototype: TextTrackCueList;
}

export interface TextTrackCue extends EventTarget {
	readonly track: TextTrack | null;
	id: string;
	startTime: number;
	endTime: number;
	pauseOnExit: boolean;
	onenter: unknown;
	onexit: unknown;
}

export interface TextTrackCueConstructor extends Function {
	readonly prototype: TextTrackCue;
}

export interface TimeRanges {
	readonly length: number;
	start(index: number): number;
	end(index: number): number;
}

export interface TimeRangesConstructor extends Function {
	readonly prototype: TimeRanges;
}

export interface TrackEvent extends Event {
	readonly track: VideoTrack | AudioTrack | TextTrack | null;
}

export interface TrackEventConstructor extends Function {
	new (type: string, eventInitDict?: TrackEventInit): TrackEvent;
	readonly prototype: TrackEvent;
}

export interface HTMLMapElement extends HTMLElement {
	name: string;
	readonly areas: HTMLCollection;
}

export interface HTMLMapElementConstructor extends Function {
	readonly prototype: HTMLMapElement;
}

export interface HTMLAreaElement extends HTMLElement {
	alt: string;
	coords: string;
	shape: string;
	download: string;
	ping?: string;
	rel: string;
	readonly relList: DOMTokenList;
	referrerPolicy: string;
	noHref: boolean;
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
	hreflang?: string;
	type?: string;
	href: string;
	target: string;
}

export interface HTMLAreaElementConstructor extends Function {
	readonly prototype: HTMLAreaElement;
}

export interface HTMLTableElement extends HTMLElement {
	caption: HTMLTableCaptionElement | null;
	createCaption(): HTMLTableCaptionElement;
	deleteCaption(): void;
	tHead: HTMLTableSectionElement | null;
	createTHead(): HTMLTableSectionElement;
	deleteTHead(): void;
	tFoot: HTMLTableSectionElement | null;
	createTFoot(): HTMLTableSectionElement;
	deleteTFoot(): void;
	readonly tBodies: HTMLCollection;
	createTBody(): HTMLTableSectionElement;
	readonly rows: HTMLCollection;
	insertRow(index?: number): HTMLTableRowElement;
	deleteRow(index: number): void;
	align: string;
	border: string;
	frame: string;
	rules: string;
	summary: string;
	width: string;
	bgColor: string;
	cellPadding: string;
	cellSpacing: string;
}

export interface HTMLTableElementConstructor extends Function {
	readonly prototype: HTMLTableElement;
}

export interface HTMLTableCaptionElement extends HTMLElement {
	align: string;
}

export interface HTMLTableCaptionElementConstructor extends Function {
	readonly prototype: HTMLTableCaptionElement;
}

export interface HTMLTableColElement extends HTMLElement {
	span: number;
	align: string;
	ch: string;
	chOff: string;
	vAlign: string;
	width: string;
}

export interface HTMLTableColElementConstructor extends Function {
	readonly prototype: HTMLTableColElement;
}

export interface HTMLTableSectionElement extends HTMLElement {
	readonly rows: HTMLCollection;
	insertRow(index?: number): HTMLTableRowElement;
	deleteRow(index: number): void;
	align: string;
	ch: string;
	chOff: string;
	vAlign: string;
}

export interface HTMLTableSectionElementConstructor extends Function {
	readonly prototype: HTMLTableSectionElement;
}

export interface HTMLTableRowElement extends HTMLElement {
	readonly rowIndex: number;
	readonly sectionRowIndex: number;
	readonly cells: HTMLCollection;
	insertCell(index?: number): HTMLTableCellElement;
	deleteCell(index: number): void;
	align: string;
	ch: string;
	chOff: string;
	vAlign: string;
	bgColor: string;
}

export interface HTMLTableRowElementConstructor extends Function {
	readonly prototype: HTMLTableRowElement;
}

export interface HTMLTableCellElement extends HTMLElement {
	colSpan: number;
	rowSpan: number;
	headers: string;
	readonly cellIndex: number;
	scope: string;
	abbr: string;
	align: string;
	axis: string;
	height: string;
	width: string;
	ch: string;
	chOff: string;
	noWrap: boolean;
	vAlign: string;
	bgColor: string;
}

export interface HTMLTableCellElementConstructor extends Function {
	readonly prototype: HTMLTableCellElement;
}

export interface HTMLFormElement extends HTMLElement {
	acceptCharset: string;
	action: string;
	autocomplete: string;
	enctype: string;
	encoding: string;
	method: string;
	name: string;
	noValidate: boolean;
	target: string;
	rel: string;
	readonly relList: DOMTokenList;
	readonly elements: HTMLFormControlsCollection;
	readonly length: number;
	submit(): void;
	requestSubmit(submitter?: HTMLElement | null): void;
	reset(): void;
	checkValidity(): boolean;
	reportValidity(): boolean;
}

export interface HTMLFormElementConstructor extends Function {
	readonly prototype: HTMLFormElement;
}

export interface HTMLLabelElement extends HTMLElement {
	readonly form: HTMLFormElement | null;
	htmlFor: string;
	readonly control: HTMLElement | null;
}

export interface HTMLLabelElementConstructor extends Function {
	readonly prototype: HTMLLabelElement;
}

export interface HTMLInputElement extends HTMLElement {
	accept: string;
	alpha?: boolean;
	alt: string;
	autocomplete: string;
	defaultChecked: boolean;
	checked: boolean;
	colorSpace?: string;
	dirName: string;
	disabled: boolean;
	readonly form: HTMLFormElement | null;
	files: FileList | null;
	formAction: string;
	formEnctype: string;
	formMethod: string;
	formNoValidate: boolean;
	formTarget: string;
	height: number;
	indeterminate: boolean;
	readonly list: HTMLDataListElement | null;
	max: string;
	maxLength: number;
	min: string;
	minLength: number;
	multiple: boolean;
	name: string;
	pattern: string;
	placeholder: string;
	readOnly: boolean;
	required: boolean;
	size: number;
	src: string;
	step: string;
	type: string;
	defaultValue: string;
	value: string;
	valueAsDate: unknown;
	valueAsNumber: number;
	width: number;
	stepUp?(n?: number): void;
	stepDown?(n?: number): void;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
	readonly labels: NodeList | null;
	select(): void;
	selectionStart: number | null;
	selectionEnd: number | null;
	selectionDirection: string | null;
	setRangeText(replacement: string): void;
	setRangeText(replacement: string, start: number, end: number, selectionMode?: SelectionMode): void;
	setSelectionRange(start: number, end: number, direction?: string): void;
	showPicker(): void;
	capture?: string;
	webkitdirectory?: boolean;
	readonly webkitEntries?: Iterable<FileSystemEntry>;
	align: string;
	useMap: string;
	popoverTargetElement?: Element | null;
	popoverTargetAction?: string;
}

export interface HTMLInputElementConstructor extends Function {
	readonly prototype: HTMLInputElement;
}

export interface HTMLButtonElement extends HTMLElement {
	command?: string;
	commandForElement?: Element | null;
	disabled: boolean;
	readonly form: HTMLFormElement | null;
	formAction: string;
	formEnctype: string;
	formMethod: string;
	formNoValidate: boolean;
	formTarget: string;
	name: string;
	type: string;
	value: string;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
	readonly labels: NodeList;
	popoverTargetElement?: Element | null;
	popoverTargetAction?: string;
}

export interface HTMLButtonElementConstructor extends Function {
	readonly prototype: HTMLButtonElement;
}

export interface HTMLSelectElement extends Omit<HTMLElement, "remove"> {
	autocomplete: string;
	disabled: boolean;
	readonly form: HTMLFormElement | null;
	multiple: boolean;
	name: string;
	required: boolean;
	size: number;
	readonly type: string;
	readonly options: HTMLOptionsCollection;
	length: number;
	item(index: number): HTMLOptionElement | null;
	namedItem(name: string): HTMLOptionElement | null;
	add(element: HTMLOptionElement | HTMLOptGroupElement, before?: HTMLElement | number | null): void;
	remove(): void;
	remove(index: number): void;
	readonly selectedOptions: HTMLCollection;
	selectedIndex: number;
	value: string;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
	showPicker?(): void;
	readonly labels: NodeList;
}

export interface HTMLSelectElementConstructor extends Function {
	readonly prototype: HTMLSelectElement;
}

export interface HTMLDataListElement extends HTMLElement {
	readonly options: HTMLCollection;
}

export interface HTMLDataListElementConstructor extends Function {
	readonly prototype: HTMLDataListElement;
}

