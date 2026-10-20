// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { GPUCanvasContext } from "./part-002.ts";
import type { FormData } from "./part-014.ts";
import type { WebGL2RenderingContext } from "./part-016.ts";
import type { SVGImageElement } from "./part-019.ts";
import type { WebGLRenderingContext } from "./part-020.ts";
import type { Event, HTMLCollection, Node, NodeList } from "./part-021.ts";
import type { DocumentFragment } from "./part-022.ts";
import type { DOMTokenList, Element, Text } from "./part-023.ts";
import type { DOMMatrix } from "./part-024.ts";
import type { VideoFrame } from "./part-027.ts";
import type { HTMLElement } from "./part-028.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLFormElement } from "./part-030.ts";
import type { ImageBitmapRenderingContext, OffscreenCanvas, Path2D, TextMetrics } from "./part-032.ts";
import type { ImageBitmap, ImageData } from "./part-034.ts";
import type { MediaStream } from "./part-039.ts";
import type { AssignedNodesOptions } from "./part-040.ts";
import type { CanvasDirection, CanvasFillRule, CanvasFontKerning, CanvasFontStretch, CanvasFontVariantCaps, CanvasLineCap, CanvasLineJoin, CanvasRenderingContext2DSettings, CanvasTextAlign, CanvasTextBaseline, CanvasTextRendering } from "./part-041.ts";
import type { DOMMatrix2DInit, DOMPointInit } from "./part-042.ts";
import type { FormDataEventInit } from "./part-043.ts";
import type { ImageDataSettings, ImageSmoothingQuality } from "./part-046.ts";
import type { SelectionMode } from "./part-052.ts";
import type { SubmitEventInit } from "./part-053.ts";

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

export interface ValidityState {
	readonly valueMissing: boolean;
	readonly typeMismatch: boolean;
	readonly patternMismatch: boolean;
	readonly tooLong: boolean;
	readonly tooShort: boolean;
	readonly rangeUnderflow: boolean;
	readonly rangeOverflow: boolean;
	readonly stepMismatch: boolean;
	readonly badInput: boolean;
	readonly customError: boolean;
	readonly valid: boolean;
}

export interface ValidityStateConstructor extends Function {
	readonly prototype: ValidityState;
}

export interface SubmitEvent extends Event {
	readonly submitter: HTMLElement | null;
}

export interface SubmitEventConstructor extends Function {
	new (type: string, eventInitDict?: SubmitEventInit): SubmitEvent;
	readonly prototype: SubmitEvent;
}

export interface FormDataEvent extends Event {
	readonly formData: FormData;
}

export interface FormDataEventConstructor extends Function {
	new (type: string, eventInitDict: FormDataEventInit): FormDataEvent;
	readonly prototype: FormDataEvent;
}

export interface HTMLDetailsElement extends HTMLElement {
	name?: string;
	open: boolean;
}

export interface HTMLDetailsElementConstructor extends Function {
	readonly prototype: HTMLDetailsElement;
}

export interface HTMLDialogElement extends HTMLElement {
	open: boolean;
	returnValue: string;
	closedBy?: string;
	show(): void;
	showModal(): void;
	close(returnValue?: string): void;
	requestClose?(returnValue?: string): void;
}

export interface HTMLDialogElementConstructor extends Function {
	readonly prototype: HTMLDialogElement;
}

export interface HTMLScriptElement extends HTMLElement {
	type: string;
	src: string;
	noModule: boolean;
	async: boolean;
	defer: boolean;
	readonly blocking?: DOMTokenList;
	crossOrigin: string | null;
	referrerPolicy: string;
	integrity: string;
	fetchPriority?: string;
	text: string;
	charset: string;
	event: string;
	htmlFor: string;
}

export interface HTMLScriptElementConstructor extends Function {
	readonly prototype: HTMLScriptElement;
	supports(type: string): boolean;
}

export interface HTMLTemplateElement extends HTMLElement {
	readonly content: DocumentFragment;
	htmlFor?: string;
	shadowRootMode: string;
	shadowRootDelegatesFocus?: boolean;
	shadowRootSerializable?: boolean;
	shadowRootSlotAssignment?: string;
	shadowRootClonable?: boolean;
	shadowRootCustomElementRegistry?: string;
}

export interface HTMLTemplateElementConstructor extends Function {
	readonly prototype: HTMLTemplateElement;
}

export interface HTMLSlotElement extends HTMLElement {
	name: string;
	assignedNodes(options?: AssignedNodesOptions): Iterable<Node>;
	assignedElements(options?: AssignedNodesOptions): Iterable<Element>;
	assign(...nodes: (Element | Text)[]): void;
}

export interface HTMLSlotElementConstructor extends Function {
	readonly prototype: HTMLSlotElement;
}

export interface HTMLCanvasElement extends HTMLElement {
	width: number;
	height: number;
	getContext(contextId: string, options?: unknown): CanvasRenderingContext2D | ImageBitmapRenderingContext | WebGLRenderingContext | WebGL2RenderingContext | GPUCanvasContext | null;
	toDataURL(type?: string, quality?: unknown): string;
	toBlob(callback: Function, type?: string, quality?: unknown): void;
	transferControlToOffscreen(): OffscreenCanvas;
	captureStream(frameRequestRate?: number): MediaStream;
}

export interface HTMLCanvasElementConstructor extends Function {
	readonly prototype: HTMLCanvasElement;
}

export interface CanvasRenderingContext2D {
	readonly canvas: HTMLCanvasElement;
	getContextAttributes(): CanvasRenderingContext2DSettings;
	save(): void;
	restore(): void;
	reset(): void;
	isContextLost?(): boolean;
	scale(x: number, y: number): void;
	rotate(angle: number): void;
	translate(x: number, y: number): void;
	transform(a: number, b: number, c: number, d: number, e: number, f: number): void;
	getTransform(): DOMMatrix;
	setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void;
	setTransform(transform?: DOMMatrix2DInit): void;
	resetTransform(): void;
	globalAlpha: number;
	globalCompositeOperation: string;
	imageSmoothingEnabled: boolean;
	imageSmoothingQuality?: ImageSmoothingQuality;
	strokeStyle: string | CanvasGradient | CanvasPattern;
	fillStyle: string | CanvasGradient | CanvasPattern;
	createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient;
	createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient;
	createConicGradient(startAngle: number, x: number, y: number): CanvasGradient;
	createPattern(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame, repetition: string): CanvasPattern | null;
	shadowOffsetX: number;
	shadowOffsetY: number;
	shadowBlur: number;
	shadowColor: string;
	filter?: string;
	clearRect(x: number, y: number, w: number, h: number): void;
	fillRect(x: number, y: number, w: number, h: number): void;
	strokeRect(x: number, y: number, w: number, h: number): void;
	beginPath(): void;
	fill(fillRule?: CanvasFillRule): void;
	fill(path: Path2D, fillRule?: CanvasFillRule): void;
	stroke(): void;
	stroke(path: Path2D): void;
	clip(fillRule?: CanvasFillRule): void;
	clip(path: Path2D, fillRule?: CanvasFillRule): void;
	isPointInPath(x: number, y: number, fillRule?: CanvasFillRule): boolean;
	isPointInPath(path: Path2D, x: number, y: number, fillRule?: CanvasFillRule): boolean;
	isPointInStroke(x: number, y: number): boolean;
	isPointInStroke(path: Path2D, x: number, y: number): boolean;
	drawFocusIfNeeded(element: Element): void;
	drawFocusIfNeeded(path: Path2D, element: Element): void;
	fillText(text: string, x: number, y: number, maxWidth?: number): void;
	strokeText(text: string, x: number, y: number, maxWidth?: number): void;
	measureText(text: string): TextMetrics;
	drawImage(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame, dx: number, dy: number): void;
	drawImage(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame, dx: number, dy: number, dw: number, dh: number): void;
	drawImage(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame, sx: number, sy: number, sw: number, sh: number, dx: number, dy: number, dw: number, dh: number): void;
	createImageData(sw: number, sh: number, settings?: ImageDataSettings): ImageData;
	createImageData(imageData: ImageData): ImageData;
	getImageData(sx: number, sy: number, sw: number, sh: number, settings?: ImageDataSettings): ImageData;
	putImageData(imageData: ImageData, dx: number, dy: number): void;
	putImageData(imageData: ImageData, dx: number, dy: number, dirtyX: number, dirtyY: number, dirtyWidth: number, dirtyHeight: number): void;
	lineWidth: number;
	lineCap: CanvasLineCap;
	lineJoin: CanvasLineJoin;
	miterLimit: number;
	setLineDash(segments: Iterable<number>): void;
	getLineDash(): Iterable<number>;
	lineDashOffset: number;
	lang?: string;
	font?: string;
	textAlign: CanvasTextAlign;
	textBaseline: CanvasTextBaseline;
	direction: CanvasDirection;
	letterSpacing?: string;
	fontKerning?: CanvasFontKerning;
	fontStretch?: CanvasFontStretch;
	fontVariantCaps?: CanvasFontVariantCaps;
	textRendering?: CanvasTextRendering;
	wordSpacing?: string;
	closePath(): void;
	moveTo(x: number, y: number): void;
	lineTo(x: number, y: number): void;
	quadraticCurveTo(cpx: number, cpy: number, x: number, y: number): void;
	bezierCurveTo(cp1x: number, cp1y: number, cp2x: number, cp2y: number, x: number, y: number): void;
	arcTo(x1: number, y1: number, x2: number, y2: number, radius: number): void;
	rect(x: number, y: number, w: number, h: number): void;
	roundRect(x: number, y: number, w: number, h: number, radii?: number | DOMPointInit | Iterable<number | DOMPointInit>): void;
	arc(x: number, y: number, radius: number, startAngle: number, endAngle: number, counterclockwise?: boolean): void;
	ellipse(x: number, y: number, radiusX: number, radiusY: number, rotation: number, startAngle: number, endAngle: number, counterclockwise?: boolean): void;
}

export interface CanvasRenderingContext2DConstructor extends Function {
	readonly prototype: CanvasRenderingContext2D;
}

export interface CanvasGradient {
	addColorStop(offset: number, color: string): void;
}

export interface CanvasGradientConstructor extends Function {
	readonly prototype: CanvasGradient;
}

export interface CanvasPattern {
	setTransform(transform?: DOMMatrix2DInit): void;
}

export interface CanvasPatternConstructor extends Function {
	readonly prototype: CanvasPattern;
}

