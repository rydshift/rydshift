// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { StylePropertyMap } from "./part-006.ts";
import type { CSSStyleDeclaration } from "./part-007.ts";
import type { Event, EventTarget, HTMLCollection, NodeList } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { EditContext, EventCounts } from "./part-011.ts";
import type { DOMPoint, DOMRect, Sensor } from "./part-013.ts";
import type { HTMLOptGroupElement, HTMLOptionElement } from "./part-017.ts";
import type { ElementInternals } from "./part-019.ts";
import type { PerformanceNavigation, PerformanceTiming } from "./part-024.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { PerformanceMark, PerformanceMeasure } from "./part-030.ts";
import type { DOMMatrixInit, DOMPointInit, DOMQuadInit, DOMRectInit } from "./part-042.ts";
import type { FocusOptions } from "./part-043.ts";
import type { GyroscopeSensorOptions, HIDCollectionInfo, HIDConnectionEventInit, HIDDeviceRequestOptions } from "./part-045.ts";
import type { MemoryMeasurement } from "./part-048.ts";
import type { PerformanceMarkOptions } from "./part-049.ts";
import type { PerformanceMeasureOptions } from "./part-050.ts";
import type { ShowPopoverOptions, TogglePopoverOptions } from "./part-053.ts";

export interface DOMRectList {
	readonly length: number;
	item(index: number): DOMRect | null;
}

export interface DOMRectListConstructor extends Function {
	readonly prototype: DOMRectList;
}

export interface DOMQuad {
	readonly p1: DOMPoint;
	readonly p2: DOMPoint;
	readonly p3: DOMPoint;
	readonly p4: DOMPoint;
	getBounds(): DOMRect;
	toJSON(): unknown;
}

export interface DOMQuadConstructor extends Function {
	new (p1?: DOMPointInit, p2?: DOMPointInit, p3?: DOMPointInit, p4?: DOMPointInit): DOMQuad;
	readonly prototype: DOMQuad;
	fromRect(other?: DOMRectInit): DOMQuad;
	fromQuad(other?: DOMQuadInit): DOMQuad;
}

export interface DOMMatrixReadOnly {
	readonly a: number;
	readonly b: number;
	readonly c: number;
	readonly d: number;
	readonly e: number;
	readonly f: number;
	readonly m11: number;
	readonly m12: number;
	readonly m13: number;
	readonly m14: number;
	readonly m21: number;
	readonly m22: number;
	readonly m23: number;
	readonly m24: number;
	readonly m31: number;
	readonly m32: number;
	readonly m33: number;
	readonly m34: number;
	readonly m41: number;
	readonly m42: number;
	readonly m43: number;
	readonly m44: number;
	readonly is2D: boolean;
	readonly isIdentity: boolean;
	translate(tx?: number, ty?: number, tz?: number): DOMMatrix;
	scale(scaleX?: number, scaleY?: number, scaleZ?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	scaleNonUniform?(scaleX?: number, scaleY?: number): DOMMatrix;
	scale3d(scale?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	rotate(rotX?: number, rotY?: number, rotZ?: number): DOMMatrix;
	rotateFromVector(x?: number, y?: number): DOMMatrix;
	rotateAxisAngle(x?: number, y?: number, z?: number, angle?: number): DOMMatrix;
	skewX(sx?: number): DOMMatrix;
	skewY(sy?: number): DOMMatrix;
	multiply(other?: DOMMatrixInit): DOMMatrix;
	flipX(): DOMMatrix;
	flipY(): DOMMatrix;
	inverse(): DOMMatrix;
	transformPoint(point?: DOMPointInit): DOMPoint;
	toFloat32Array(): unknown;
	toFloat64Array(): unknown;
	toJSON(): unknown;
}

export interface DOMMatrixReadOnlyConstructor extends Function {
	new (init?: string | Iterable<number>): DOMMatrixReadOnly;
	readonly prototype: DOMMatrixReadOnly;
	fromMatrix(other?: DOMMatrixInit): DOMMatrixReadOnly;
	fromFloat32Array(array32: unknown): DOMMatrixReadOnly;
	fromFloat64Array(array64: unknown): DOMMatrixReadOnly;
}

export interface DOMMatrix extends Omit<DOMMatrixReadOnly, "a" | "b" | "c" | "d" | "e" | "f" | "m11" | "m12" | "m13" | "m14" | "m21" | "m22" | "m23" | "m24" | "m31" | "m32" | "m33" | "m34" | "m41" | "m42" | "m43" | "m44"> {
	a: number;
	b: number;
	c: number;
	d: number;
	e: number;
	f: number;
	m11: number;
	m12: number;
	m13: number;
	m14: number;
	m21: number;
	m22: number;
	m23: number;
	m24: number;
	m31: number;
	m32: number;
	m33: number;
	m34: number;
	m41: number;
	m42: number;
	m43: number;
	m44: number;
	multiplySelf(other?: DOMMatrixInit): DOMMatrix;
	preMultiplySelf(other?: DOMMatrixInit): DOMMatrix;
	translateSelf(tx?: number, ty?: number, tz?: number): DOMMatrix;
	scaleSelf(scaleX?: number, scaleY?: number, scaleZ?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	scale3dSelf(scale?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	rotateSelf(rotX?: number, rotY?: number, rotZ?: number): DOMMatrix;
	rotateFromVectorSelf(x?: number, y?: number): DOMMatrix;
	rotateAxisAngleSelf(x?: number, y?: number, z?: number, angle?: number): DOMMatrix;
	skewXSelf(sx?: number): DOMMatrix;
	skewYSelf(sy?: number): DOMMatrix;
	invertSelf(): DOMMatrix;
	setMatrixValue(transformList: string): DOMMatrix;
}

export interface DOMMatrixConstructor extends Function {
	new (init?: string | Iterable<number>): DOMMatrix;
	readonly prototype: DOMMatrix;
	fromMatrix(other?: DOMMatrixInit): DOMMatrix;
	fromFloat32Array(array32: unknown): DOMMatrix;
	fromFloat64Array(array64: unknown): DOMMatrix;
}

export interface Gyroscope extends Sensor {
	readonly x: number | null;
	readonly y: number | null;
	readonly z: number | null;
}

export interface GyroscopeConstructor extends Function {
	new (sensorOptions?: GyroscopeSensorOptions): Gyroscope;
	readonly prototype: Gyroscope;
}

export interface HID extends EventTarget {
	onconnect: unknown;
	ondisconnect: unknown;
	getDevices(): Promise<Iterable<HIDDevice>>;
	requestDevice(options: HIDDeviceRequestOptions): Promise<Iterable<HIDDevice>>;
}

export interface HIDConstructor extends Function {
	readonly prototype: HID;
}

export interface HIDDevice extends EventTarget {
	oninputreport: unknown;
	readonly opened: boolean;
	readonly vendorId: number;
	readonly productId: number;
	readonly productName: string;
	readonly collections: Iterable<HIDCollectionInfo>;
	open(): Promise<void>;
	close(): Promise<void>;
	forget?(): Promise<void>;
	sendReport(reportId: number, data: ArrayBuffer | ArrayBufferView): Promise<void>;
	sendFeatureReport(reportId: number, data: ArrayBuffer | ArrayBufferView): Promise<void>;
	receiveFeatureReport(reportId: number): Promise<DataView>;
}

export interface HIDDeviceConstructor extends Function {
	readonly prototype: HIDDevice;
}

export interface HIDConnectionEvent extends Event {
	readonly device: HIDDevice;
}

export interface HIDConnectionEventConstructor extends Function {
	new (type: string, eventInitDict: HIDConnectionEventInit): HIDConnectionEvent;
	readonly prototype: HIDConnectionEvent;
}

export interface HIDInputReportEvent extends Event {
	readonly device: HIDDevice;
	readonly reportId: number;
	readonly data: DataView;
}

export interface HIDInputReportEventConstructor extends Function {
	readonly prototype: HIDInputReportEvent;
}

export interface Performance extends EventTarget {
	now(): number;
	readonly timeOrigin: number;
	toJSON(): unknown;
	readonly eventCounts?: EventCounts;
	readonly interactionCount?: number;
	readonly timing: PerformanceTiming;
	readonly navigation?: PerformanceNavigation;
	measureUserAgentSpecificMemory?(): Promise<MemoryMeasurement>;
	getEntries(): Iterable<PerformanceEntry>;
	getEntriesByType(type: string): Iterable<PerformanceEntry>;
	getEntriesByName(name: string, type?: string): Iterable<PerformanceEntry>;
	clearResourceTimings(): void;
	setResourceTimingBufferSize(maxSize: number): void;
	onresourcetimingbufferfull: unknown;
	mark(markName: string, markOptions?: PerformanceMarkOptions): PerformanceMark;
	clearMarks(markName?: string): void;
	measure(measureName: string, startOrMeasureOptions?: string | PerformanceMeasureOptions, endMark?: string): PerformanceMeasure;
	clearMeasures(measureName?: string): void;
}

export interface PerformanceConstructor extends Function {
	readonly prototype: Performance;
}

export interface HTMLAllCollection {
	readonly length?: number;
	namedItem(name: string): HTMLCollection | Element | null;
	item(nameOrIndex?: string): HTMLCollection | Element | null;
}

export interface HTMLAllCollectionConstructor extends Function {
	readonly prototype: HTMLAllCollection;
}

export interface HTMLFormControlsCollection extends Omit<HTMLCollection, "namedItem"> {
	namedItem(name: string): RadioNodeList | Element | null;
}

export interface HTMLFormControlsCollectionConstructor extends Function {
	readonly prototype: HTMLFormControlsCollection;
}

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
	readonly offsetParent: Element | null;
	readonly offsetTop: number;
	readonly offsetLeft: number;
	readonly offsetWidth: number;
	readonly offsetHeight: number;
	editContext?: EditContext | null;
	readonly attributeStyleMap?: StylePropertyMap;
	readonly style: CSSStyleDeclaration;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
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
	onselectstart?: unknown;
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
	onbeforexrselect?: unknown;
	contentEditable: string;
	enterKeyHint: string;
	readonly isContentEditable: boolean;
	inputMode: string;
	virtualKeyboardPolicy?: string;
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

