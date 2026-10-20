// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { FileSystemHandle } from "./part-001.ts";
import type { GPUCanvasContext } from "./part-002.ts";
import type { FileSystemEntry } from "./part-007.ts";
import type { MouseEvent } from "./part-011.ts";
import type { PerformanceEntry } from "./part-013.ts";
import type { FormData } from "./part-014.ts";
import type { Blob, File, FileList, WebGL2RenderingContext } from "./part-016.ts";
import type { SVGImageElement } from "./part-019.ts";
import type { WebGLRenderingContext } from "./part-020.ts";
import type { Event, EventTarget, Node, NodeList } from "./part-021.ts";
import type { ShadowRoot } from "./part-022.ts";
import type { Element } from "./part-023.ts";
import type { DOMMatrix } from "./part-024.ts";
import type { VideoFrame } from "./part-027.ts";
import type { HTMLElement } from "./part-028.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLFormElement } from "./part-030.ts";
import type { CanvasGradient, CanvasPattern, HTMLCanvasElement, ValidityState } from "./part-031.ts";
import type { ImageBitmap, ImageData } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { CanvasDirection, CanvasFillRule, CanvasFontKerning, CanvasFontStretch, CanvasFontVariantCaps, CanvasLineCap, CanvasLineJoin, CanvasRenderingContext2DSettings, CanvasTextAlign, CanvasTextBaseline, CanvasTextRendering, CloseWatcherOptions, CommandEventInit } from "./part-041.ts";
import type { DOMMatrix2DInit, DOMPointInit } from "./part-042.ts";
import type { DragEventInit, ElementDefinitionOptions } from "./part-043.ts";
import type { ImageDataSettings, ImageEncodeOptions, ImageSmoothingQuality } from "./part-046.ts";
import type { OffscreenRenderingContextId } from "./part-049.ts";
import type { ToggleEventInit } from "./part-053.ts";
import type { ValidityStateFlags } from "./part-054.ts";

export interface TextMetrics {
	readonly width: number;
	readonly actualBoundingBoxLeft: number;
	readonly actualBoundingBoxRight: number;
	readonly fontBoundingBoxAscent: number;
	readonly fontBoundingBoxDescent: number;
	readonly actualBoundingBoxAscent: number;
	readonly actualBoundingBoxDescent: number;
	readonly emHeightAscent?: number;
	readonly emHeightDescent?: number;
	readonly hangingBaseline: number;
	readonly alphabeticBaseline: number;
	readonly ideographicBaseline: number;
}

export interface TextMetricsConstructor extends Function {
	readonly prototype: TextMetrics;
}

export interface Path2D {
	addPath(path: Path2D, transform?: DOMMatrix2DInit): void;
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

export interface Path2DConstructor extends Function {
	new (path?: Path2D | string): Path2D;
	readonly prototype: Path2D;
}

export interface ImageBitmapRenderingContext {
	readonly canvas: HTMLCanvasElement | OffscreenCanvas;
	transferFromImageBitmap(bitmap: ImageBitmap | null): void;
}

export interface ImageBitmapRenderingContextConstructor extends Function {
	readonly prototype: ImageBitmapRenderingContext;
}

export interface OffscreenCanvas extends EventTarget {
	width: number;
	height: number;
	getContext(contextId: OffscreenRenderingContextId, options?: unknown): OffscreenCanvasRenderingContext2D | ImageBitmapRenderingContext | WebGLRenderingContext | WebGL2RenderingContext | GPUCanvasContext | null;
	transferToImageBitmap(): ImageBitmap;
	convertToBlob(options?: ImageEncodeOptions): Promise<Blob>;
	oncontextlost?: unknown;
	oncontextrestored?: unknown;
}

export interface OffscreenCanvasConstructor extends Function {
	new (width: number, height: number): OffscreenCanvas;
	readonly prototype: OffscreenCanvas;
}

export interface OffscreenCanvasRenderingContext2D {
	readonly canvas: OffscreenCanvas;
	getContextAttributes?(): CanvasRenderingContext2DSettings;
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

export interface OffscreenCanvasRenderingContext2DConstructor extends Function {
	readonly prototype: OffscreenCanvasRenderingContext2D;
}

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
	getAsFileSystemHandle?(): Promise<FileSystemHandle | null>;
	webkitGetAsEntry?(): FileSystemEntry | null;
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

