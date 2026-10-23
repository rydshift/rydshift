// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { FileList } from "./part-000.ts";
import type { HTMLCollection, NodeList } from "./part-008.ts";
import type { DOMTokenList, Element } from "./part-010.ts";
import type { FileSystemEntry } from "./part-011.ts";
import type { HTMLElement, HTMLFormControlsCollection, HTMLOptionsCollection } from "./part-014.ts";
import type { ValidityState } from "./part-018.ts";
import type { SelectionMode } from "./part-052.ts";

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
	webkitdirectory?: boolean;
	readonly webkitEntries?: Iterable<FileSystemEntry>;
	align: string;
	useMap: string;
	capture?: string;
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

export interface HTMLOptGroupElement extends HTMLElement {
	disabled?: boolean;
	label: string;
}

export interface HTMLOptGroupElementConstructor extends Function {
	readonly prototype: HTMLOptGroupElement;
}

export interface HTMLOptionElement extends HTMLElement {
	disabled: boolean;
	readonly form: HTMLFormElement | null;
	label: string;
	defaultSelected: boolean;
	selected: boolean;
	value: string;
	text: string;
	readonly index: number;
}

export interface HTMLOptionElementConstructor extends Function {
	readonly prototype: HTMLOptionElement;
}

export interface HTMLTextAreaElement extends HTMLElement {
	autocomplete: string;
	cols: number;
	dirName: string;
	disabled: boolean;
	readonly form: HTMLFormElement | null;
	maxLength: number;
	minLength: number;
	name: string;
	placeholder: string;
	readOnly: boolean;
	required: boolean;
	rows: number;
	wrap: string;
	readonly type: string;
	defaultValue: string;
	value: string;
	readonly textLength: number;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
	readonly labels: NodeList;
	select(): void;
	selectionStart: number;
	selectionEnd: number;
	selectionDirection: string;
	setRangeText(replacement: string): void;
	setRangeText(replacement: string, start: number, end: number, selectionMode?: SelectionMode): void;
	setSelectionRange(start: number, end: number, direction?: string): void;
}

export interface HTMLTextAreaElementConstructor extends Function {
	readonly prototype: HTMLTextAreaElement;
}

export interface HTMLOutputElement extends HTMLElement {
	readonly htmlFor: DOMTokenList;
	readonly form: HTMLFormElement | null;
	name: string;
	readonly type: string;
	defaultValue: string;
	value: string;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
	readonly labels: NodeList;
}

export interface HTMLOutputElementConstructor extends Function {
	readonly prototype: HTMLOutputElement;
}

export interface HTMLProgressElement extends HTMLElement {
	value: number;
	max: number;
	readonly position: number;
	readonly labels: NodeList;
}

export interface HTMLProgressElementConstructor extends Function {
	readonly prototype: HTMLProgressElement;
}

export interface HTMLMeterElement extends HTMLElement {
	value: number;
	min: number;
	max: number;
	low: number;
	high: number;
	optimum: number;
	readonly labels: NodeList;
}

export interface HTMLMeterElementConstructor extends Function {
	readonly prototype: HTMLMeterElement;
}

export interface HTMLFieldSetElement extends HTMLElement {
	disabled: boolean;
	readonly form: HTMLFormElement | null;
	name: string;
	readonly type: string;
	readonly elements: HTMLCollection;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
}

export interface HTMLFieldSetElementConstructor extends Function {
	readonly prototype: HTMLFieldSetElement;
}

export interface HTMLLegendElement extends HTMLElement {
	readonly form: HTMLFormElement | null;
	align: string;
}

export interface HTMLLegendElementConstructor extends Function {
	readonly prototype: HTMLLegendElement;
}

export interface HTMLSelectedContentElement extends HTMLElement {

}

export interface HTMLSelectedContentElementConstructor extends Function {
	readonly prototype: HTMLSelectedContentElement;
}

