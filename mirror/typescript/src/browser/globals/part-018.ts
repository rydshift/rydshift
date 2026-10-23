// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { SVGImageElement } from "./part-002.ts";
import type { Event, EventTarget, Node } from "./part-008.ts";
import type { DocumentFragment } from "./part-009.ts";
import type { DOMTokenList, Element, Text } from "./part-010.ts";
import type { DOMMatrix, HTMLElement } from "./part-014.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLVideoElement } from "./part-016.ts";
import type { ImageBitmap, ImageData } from "./part-021.ts";
import type { MediaStream } from "./part-024.ts";
import type { VideoFrame } from "./part-032.ts";
import type { WebGLRenderingContext } from "./part-033.ts";
import type { WebGL2RenderingContext } from "./part-034.ts";
import type { GPUCanvasContext } from "./part-035.ts";
import type { FormData } from "./part-039.ts";
import type { AssignedNodesOptions } from "./part-040.ts";
import type { CanvasDirection, CanvasFillRule, CanvasFontKerning, CanvasFontStretch, CanvasFontVariantCaps, CanvasLineCap, CanvasLineJoin, CanvasRenderingContext2DSettings, CanvasTextAlign, CanvasTextBaseline, CanvasTextRendering } from "./part-041.ts";
import type { DOMMatrix2DInit, DOMPointInit } from "./part-042.ts";
import type { FormDataEventInit } from "./part-043.ts";
import type { ImageDataSettings, ImageEncodeOptions, ImageSmoothingQuality } from "./part-046.ts";
import type { OffscreenRenderingContextId } from "./part-049.ts";
import type { SubmitEventInit } from "./part-053.ts";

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

