// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { LargestContentfulPaint } from "./part-012.ts";
import type { CSSKeywordValue, CSSNumericValue, CSSStyleValue, PerformanceEntry } from "./part-013.ts";
import type { Blob, File } from "./part-016.ts";
import type { XRSpace } from "./part-017.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { Document } from "./part-022.ts";
import type { DOMTokenList } from "./part-023.ts";
import type { DOMMatrix, DOMMatrixReadOnly, DOMPointReadOnly } from "./part-024.ts";
import type { HTMLElement } from "./part-028.ts";
import type { HTMLFormElement } from "./part-030.ts";
import type { Window } from "./part-033.ts";
import type { URL } from "./part-038.ts";
import type { URLSearchParams } from "./part-039.ts";
import type { CSSMathOperator, CSSMatrixComponentOptions } from "./part-041.ts";
import type { DocumentPictureInPictureOptions } from "./part-042.ts";
import type { FenceEvent } from "./part-043.ts";
import type { NavigationType } from "./part-048.ts";
import type { PrivateToken, ProgressEventInit } from "./part-050.ts";
import type { XMLHttpRequestResponseType } from "./part-055.ts";

export interface CSSUnitValue extends CSSNumericValue {
	value: number;
	readonly unit: string;
}

export interface CSSUnitValueConstructor extends Function {
	new (value: number, unit: string | URL): CSSUnitValue;
	readonly prototype: CSSUnitValue;
}

export interface CSSMathValue extends CSSNumericValue {
	readonly operator: CSSMathOperator;
}

export interface CSSMathValueConstructor extends Function {
	readonly prototype: CSSMathValue;
}

export interface CSSMathSum extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathSumConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathSum;
	readonly prototype: CSSMathSum;
}

export interface CSSMathProduct extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathProductConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathProduct;
	readonly prototype: CSSMathProduct;
}

export interface CSSMathNegate extends CSSMathValue {
	readonly value: CSSNumericValue;
}

export interface CSSMathNegateConstructor extends Function {
	new (arg: number | CSSNumericValue): CSSMathNegate;
	readonly prototype: CSSMathNegate;
}

export interface CSSMathInvert extends CSSMathValue {
	readonly value: CSSNumericValue;
}

export interface CSSMathInvertConstructor extends Function {
	new (arg: number | CSSNumericValue): CSSMathInvert;
	readonly prototype: CSSMathInvert;
}

export interface CSSMathMin extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathMinConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathMin;
	readonly prototype: CSSMathMin;
}

export interface CSSMathMax extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathMaxConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathMax;
	readonly prototype: CSSMathMax;
}

export interface CSSMathClamp extends CSSMathValue {
	readonly lower: CSSNumericValue;
	readonly value: CSSNumericValue;
	readonly upper: CSSNumericValue;
}

export interface CSSMathClampConstructor extends Function {
	new (lower: number | CSSNumericValue, value: number | CSSNumericValue, upper: number | CSSNumericValue): CSSMathClamp;
	readonly prototype: CSSMathClamp;
}

export interface CSSNumericArray {
	values(): IterableIterator<CSSNumericValue>;
	readonly length: number;
}

export interface CSSNumericArrayConstructor extends Function {
	readonly prototype: CSSNumericArray;
}

export interface CSSTransformValue extends CSSStyleValue {
	values(): IterableIterator<CSSTransformComponent>;
	readonly length: number;
	readonly is2D: boolean;
	toMatrix(): DOMMatrix;
}

export interface CSSTransformValueConstructor extends Function {
	new (transforms: Iterable<CSSTransformComponent>): CSSTransformValue;
	readonly prototype: CSSTransformValue;
}

export interface CSSTransformComponent {
	is2D: boolean;
	toMatrix(): DOMMatrix;
}

export interface CSSTransformComponentConstructor extends Function {
	readonly prototype: CSSTransformComponent;
}

export interface CSSTranslate extends CSSTransformComponent {
	x: CSSNumericValue;
	y: CSSNumericValue;
	z: CSSNumericValue;
}

export interface CSSTranslateConstructor extends Function {
	new (x: CSSNumericValue, y: CSSNumericValue, z?: CSSNumericValue): CSSTranslate;
	readonly prototype: CSSTranslate;
}

export interface CSSRotate extends CSSTransformComponent {
	x: number | CSSNumericValue;
	y: number | CSSNumericValue;
	z: number | CSSNumericValue;
	angle: CSSNumericValue;
}

export interface CSSRotateConstructor extends Function {
	new (angle: CSSNumericValue): CSSRotate;
	new (x: number | CSSNumericValue, y: number | CSSNumericValue, z: number | CSSNumericValue, angle: CSSNumericValue): CSSRotate;
	readonly prototype: CSSRotate;
}

export interface CSSScale extends CSSTransformComponent {
	x: number | CSSNumericValue;
	y: number | CSSNumericValue;
	z: number | CSSNumericValue;
}

export interface CSSScaleConstructor extends Function {
	new (x: number | CSSNumericValue, y: number | CSSNumericValue, z?: number | CSSNumericValue): CSSScale;
	readonly prototype: CSSScale;
}

export interface CSSSkew extends CSSTransformComponent {
	ax: CSSNumericValue;
	ay: CSSNumericValue;
}

export interface CSSSkewConstructor extends Function {
	new (ax: CSSNumericValue, ay: CSSNumericValue): CSSSkew;
	readonly prototype: CSSSkew;
}

export interface CSSSkewX extends CSSTransformComponent {
	ax: CSSNumericValue;
}

export interface CSSSkewXConstructor extends Function {
	new (ax: CSSNumericValue): CSSSkewX;
	readonly prototype: CSSSkewX;
}

export interface CSSSkewY extends CSSTransformComponent {
	ay: CSSNumericValue;
}

export interface CSSSkewYConstructor extends Function {
	new (ay: CSSNumericValue): CSSSkewY;
	readonly prototype: CSSSkewY;
}

export interface CSSPerspective extends CSSTransformComponent {
	length: CSSNumericValue | string | CSSKeywordValue;
}

export interface CSSPerspectiveConstructor extends Function {
	new (length: CSSNumericValue | string | CSSKeywordValue): CSSPerspective;
	readonly prototype: CSSPerspective;
}

export interface CSSMatrixComponent extends CSSTransformComponent {
	matrix: DOMMatrix;
}

export interface CSSMatrixComponentConstructor extends Function {
	new (matrix: DOMMatrixReadOnly, options?: CSSMatrixComponentOptions): CSSMatrixComponent;
	readonly prototype: CSSMatrixComponent;
}

export interface CSSImageValue extends CSSStyleValue {

}

export interface CSSImageValueConstructor extends Function {
	readonly prototype: CSSImageValue;
}

export interface InteractionContentfulPaint extends PerformanceEntry {
	readonly largestContentfulPaint: LargestContentfulPaint;
	readonly interactionId: number;
	toJSON(): unknown;
	readonly paintTime: number;
	readonly presentationTime: number | null;
}

export interface InteractionContentfulPaintConstructor extends Function {
	readonly prototype: InteractionContentfulPaint;
}

export interface PerformanceSoftNavigation extends PerformanceEntry {
	readonly navigationType: NavigationType;
	readonly interactionId: number;
	getLargestInteractionContentfulPaint(): InteractionContentfulPaint | null;
	toJSON(): unknown;
	readonly paintTime: number;
	readonly presentationTime: number | null;
}

export interface PerformanceSoftNavigationConstructor extends Function {
	readonly prototype: PerformanceSoftNavigation;
}

export interface XMLHttpRequestEventTarget extends EventTarget {

}

export interface XMLHttpRequestEventTargetConstructor extends Function {
	readonly prototype: XMLHttpRequestEventTarget;
}

export interface XMLHttpRequestUpload extends XMLHttpRequestEventTarget {

}

export interface XMLHttpRequestUploadConstructor extends Function {
	readonly prototype: XMLHttpRequestUpload;
}

export interface XMLHttpRequest extends XMLHttpRequestEventTarget {
	onreadystatechange: unknown;
	readonly readyState: number;
	open(method: string, url: string | URL): void;
	open(method: string, url: string | URL, async: boolean, username?: string | URL | null, password?: string | URL | null): void;
	setRequestHeader(name: string, value: string): void;
	timeout: number;
	withCredentials: boolean;
	readonly upload: XMLHttpRequestUpload;
	send(body?: Document | Blob | ArrayBuffer | ArrayBufferView | FormData | URLSearchParams | string | URL | null): void;
	abort(): void;
	readonly responseURL: string;
	readonly status: number;
	readonly statusText: string;
	getResponseHeader(name: string): string | null;
	getAllResponseHeaders(): string;
	overrideMimeType(mime: string): void;
	responseType: XMLHttpRequestResponseType;
	readonly response: unknown;
	readonly responseText: string;
	readonly responseXML: Document | null;
	setPrivateToken?(privateToken: PrivateToken): void;
}

export interface XMLHttpRequestConstructor extends Function {
	new (): XMLHttpRequest;
	readonly prototype: XMLHttpRequest;
}

export interface FormData {
	append(name: string | URL, value: string | URL): void;
	append(name: string | URL, blobValue: Blob, filename?: string | URL): void;
	delete(name: string | URL): void;
	get(name: string | URL): File | string | null;
	getAll(name: string | URL): Iterable<File | string>;
	has(name: string | URL): boolean;
	set(name: string | URL, value: string | URL): void;
	set(name: string | URL, blobValue: Blob, filename?: string | URL): void;
	entries(): IterableIterator<[string, File | string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<File | string>;
}

export interface FormDataConstructor extends Function {
	new (form?: HTMLFormElement, submitter?: HTMLElement | null): FormData;
	readonly prototype: FormData;
}

export interface ProgressEvent extends Event {
	readonly lengthComputable: boolean;
	readonly loaded: number;
	readonly total: number;
}

export interface ProgressEventConstructor extends Function {
	new (type: string, eventInitDict?: ProgressEventInit): ProgressEvent;
	readonly prototype: ProgressEvent;
}

export interface XRLightProbe extends EventTarget {
	readonly probeSpace: XRSpace;
	onreflectionchange: unknown;
}

export interface XRLightProbeConstructor extends Function {
	readonly prototype: XRLightProbe;
}

export interface XRLightEstimate {
	readonly sphericalHarmonicsCoefficients: unknown;
	readonly primaryLightDirection: DOMPointReadOnly;
	readonly primaryLightIntensity: DOMPointReadOnly;
}

export interface XRLightEstimateConstructor extends Function {
	readonly prototype: XRLightEstimate;
}

export interface HTMLFencedFrameElement extends HTMLElement {
	config: FencedFrameConfig | null;
	width: string;
	height: string;
	readonly sandbox: DOMTokenList;
	allow: string;
}

export interface HTMLFencedFrameElementConstructor extends Function {
	readonly prototype: HTMLFencedFrameElement;
}

export interface FencedFrameConfig {

}

export interface FencedFrameConfigConstructor extends Function {
	readonly prototype: FencedFrameConfig;
}

export interface Fence {
	reportEvent(event?: FenceEvent | string): void;
	setReportEventDataForAutomaticBeacons(event?: FenceEvent): void;
	getNestedConfigs(): Iterable<FencedFrameConfig>;
}

export interface FenceConstructor extends Function {
	readonly prototype: Fence;
}

export interface DocumentPictureInPicture extends EventTarget {
	requestWindow(options?: DocumentPictureInPictureOptions): Promise<Window>;
	readonly window: Window;
	onenter: unknown;
}

export interface DocumentPictureInPictureConstructor extends Function {
	readonly prototype: DocumentPictureInPicture;
}

