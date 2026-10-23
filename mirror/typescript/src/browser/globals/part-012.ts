// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { SVGAnimatedBoolean, SVGAnimatedEnumeration, SVGAnimatedInteger, SVGAnimatedLength, SVGAnimatedNumber, SVGAnimatedString, SVGElement } from "./part-001.ts";
import type { SVGAnimatedNumberList, SVGAnimatedPreserveAspectRatio } from "./part-002.ts";
import type { AbortSignal } from "./part-008.ts";
import type { FencedFrameConfig } from "./part-011.ts";
import type { ReadableStream } from "./part-028.ts";
import type { URL, URLSearchParams } from "./part-029.ts";
import type { FormData } from "./part-039.ts";
import type { FenceEvent } from "./part-043.ts";
import type { IPAddressSpace } from "./part-046.ts";
import type { ReferrerPolicy, RequestCache, RequestCredentials, RequestDestination, RequestDuplex, RequestInit, RequestMode, RequestRedirect, ResponseInit, ResponseType } from "./part-052.ts";

export interface Fence {
	reportEvent(event?: FenceEvent | string): void;
	setReportEventDataForAutomaticBeacons(event?: FenceEvent): void;
	getNestedConfigs(): Iterable<FencedFrameConfig>;
}

export interface FenceConstructor extends Function {
	readonly prototype: Fence;
}

export interface Headers {
	append(name: string, value: string): void;
	delete(name: string): void;
	get(name: string): string | null;
	getSetCookie(): Iterable<string>;
	has(name: string): boolean;
	set(name: string, value: string): void;
	entries(): IterableIterator<[string, string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<string>;
}

export interface HeadersConstructor extends Function {
	new (init?: Iterable<Iterable<string>> | Record<string, string>): Headers;
	readonly prototype: Headers;
}

export interface Request {
	readonly method: string;
	readonly url: string;
	readonly headers: Headers;
	readonly destination: RequestDestination;
	readonly referrer: string;
	readonly referrerPolicy: ReferrerPolicy;
	readonly mode: RequestMode;
	readonly credentials: RequestCredentials;
	readonly cache: RequestCache;
	readonly redirect: RequestRedirect;
	readonly integrity: string;
	readonly keepalive?: boolean;
	readonly isReloadNavigation?: boolean;
	readonly isHistoryNavigation?: boolean;
	readonly signal: AbortSignal;
	readonly duplex?: RequestDuplex;
	clone(): Request;
	readonly targetAddressSpace?: IPAddressSpace;
	readonly body?: ReadableStream | null;
	readonly bodyUsed: boolean;
	arrayBuffer(): Promise<ArrayBuffer>;
	blob(): Promise<Blob>;
	bytes?(): Promise<Uint8Array>;
	formData?(): Promise<FormData>;
	json(): Promise<unknown>;
	text(): Promise<string>;
	textStream?(): ReadableStream;
}

export interface RequestConstructor extends Function {
	new (input: Request | string | URL, init?: RequestInit): Request;
	readonly prototype: Request;
}

export interface Response {
	readonly type: ResponseType;
	readonly url: string;
	readonly redirected: boolean;
	readonly status: number;
	readonly ok: boolean;
	readonly statusText: string;
	readonly headers: Headers;
	clone(): Response;
	readonly body: ReadableStream | null;
	readonly bodyUsed: boolean;
	arrayBuffer(): Promise<ArrayBuffer>;
	blob(): Promise<Blob>;
	bytes?(): Promise<Uint8Array>;
	formData?(): Promise<FormData>;
	json(): Promise<unknown>;
	text(): Promise<string>;
	textStream?(): ReadableStream;
}

export interface ResponseConstructor extends Function {
	new (body?: ReadableStream | Blob | ArrayBuffer | ArrayBufferView | FormData | URLSearchParams | string | URL | null, init?: ResponseInit): Response;
	readonly prototype: Response;
	error(): Response;
	redirect(url: string | URL, status?: number): Response;
	json(data: unknown, init?: ResponseInit): Response;
}

export interface FetchLaterResult {
	readonly activated: boolean;
}

export interface FetchLaterResultConstructor extends Function {
	readonly prototype: FetchLaterResult;
}

export interface SVGFilterElement extends SVGElement {
	readonly filterUnits: SVGAnimatedEnumeration;
	readonly primitiveUnits: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
}

export interface SVGFilterElementConstructor extends Function {
	readonly prototype: SVGFilterElement;
}

export interface SVGFEBlendElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly in2: SVGAnimatedString;
	readonly mode: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEBlendElementConstructor extends Function {
	readonly prototype: SVGFEBlendElement;
}

export interface SVGFEColorMatrixElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly type: SVGAnimatedEnumeration;
	readonly values: SVGAnimatedNumberList;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEColorMatrixElementConstructor extends Function {
	readonly prototype: SVGFEColorMatrixElement;
}

export interface SVGFEComponentTransferElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEComponentTransferElementConstructor extends Function {
	readonly prototype: SVGFEComponentTransferElement;
}

export interface SVGComponentTransferFunctionElement extends SVGElement {
	readonly type: SVGAnimatedEnumeration;
	readonly tableValues: SVGAnimatedNumberList;
	readonly slope: SVGAnimatedNumber;
	readonly intercept: SVGAnimatedNumber;
	readonly amplitude: SVGAnimatedNumber;
	readonly exponent: SVGAnimatedNumber;
	readonly offset: SVGAnimatedNumber;
}

export interface SVGComponentTransferFunctionElementConstructor extends Function {
	readonly prototype: SVGComponentTransferFunctionElement;
}

export interface SVGFEFuncRElement extends SVGComponentTransferFunctionElement {

}

export interface SVGFEFuncRElementConstructor extends Function {
	readonly prototype: SVGFEFuncRElement;
}

export interface SVGFEFuncGElement extends SVGComponentTransferFunctionElement {

}

export interface SVGFEFuncGElementConstructor extends Function {
	readonly prototype: SVGFEFuncGElement;
}

export interface SVGFEFuncBElement extends SVGComponentTransferFunctionElement {

}

export interface SVGFEFuncBElementConstructor extends Function {
	readonly prototype: SVGFEFuncBElement;
}

export interface SVGFEFuncAElement extends SVGComponentTransferFunctionElement {

}

export interface SVGFEFuncAElementConstructor extends Function {
	readonly prototype: SVGFEFuncAElement;
}

export interface SVGFECompositeElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly in2: SVGAnimatedString;
	readonly operator: SVGAnimatedEnumeration;
	readonly k1: SVGAnimatedNumber;
	readonly k2: SVGAnimatedNumber;
	readonly k3: SVGAnimatedNumber;
	readonly k4: SVGAnimatedNumber;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFECompositeElementConstructor extends Function {
	readonly prototype: SVGFECompositeElement;
}

export interface SVGFEConvolveMatrixElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly orderX: SVGAnimatedInteger;
	readonly orderY: SVGAnimatedInteger;
	readonly kernelMatrix: SVGAnimatedNumberList;
	readonly divisor: SVGAnimatedNumber;
	readonly bias: SVGAnimatedNumber;
	readonly targetX: SVGAnimatedInteger;
	readonly targetY: SVGAnimatedInteger;
	readonly edgeMode: SVGAnimatedEnumeration;
	readonly kernelUnitLengthX: SVGAnimatedNumber;
	readonly kernelUnitLengthY: SVGAnimatedNumber;
	readonly preserveAlpha: SVGAnimatedBoolean;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEConvolveMatrixElementConstructor extends Function {
	readonly prototype: SVGFEConvolveMatrixElement;
}

export interface SVGFEDiffuseLightingElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly surfaceScale: SVGAnimatedNumber;
	readonly diffuseConstant: SVGAnimatedNumber;
	readonly kernelUnitLengthX: SVGAnimatedNumber;
	readonly kernelUnitLengthY: SVGAnimatedNumber;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEDiffuseLightingElementConstructor extends Function {
	readonly prototype: SVGFEDiffuseLightingElement;
}

export interface SVGFEDistantLightElement extends SVGElement {
	readonly azimuth: SVGAnimatedNumber;
	readonly elevation: SVGAnimatedNumber;
}

export interface SVGFEDistantLightElementConstructor extends Function {
	readonly prototype: SVGFEDistantLightElement;
}

export interface SVGFEPointLightElement extends SVGElement {
	readonly x: SVGAnimatedNumber;
	readonly y: SVGAnimatedNumber;
	readonly z: SVGAnimatedNumber;
}

export interface SVGFEPointLightElementConstructor extends Function {
	readonly prototype: SVGFEPointLightElement;
}

export interface SVGFESpotLightElement extends SVGElement {
	readonly x: SVGAnimatedNumber;
	readonly y: SVGAnimatedNumber;
	readonly z: SVGAnimatedNumber;
	readonly pointsAtX: SVGAnimatedNumber;
	readonly pointsAtY: SVGAnimatedNumber;
	readonly pointsAtZ: SVGAnimatedNumber;
	readonly specularExponent: SVGAnimatedNumber;
	readonly limitingConeAngle: SVGAnimatedNumber;
}

export interface SVGFESpotLightElementConstructor extends Function {
	readonly prototype: SVGFESpotLightElement;
}

export interface SVGFEDisplacementMapElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly in2: SVGAnimatedString;
	readonly scale: SVGAnimatedNumber;
	readonly xChannelSelector: SVGAnimatedEnumeration;
	readonly yChannelSelector: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEDisplacementMapElementConstructor extends Function {
	readonly prototype: SVGFEDisplacementMapElement;
}

export interface SVGFEDropShadowElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly dx: SVGAnimatedNumber;
	readonly dy: SVGAnimatedNumber;
	readonly stdDeviationX: SVGAnimatedNumber;
	readonly stdDeviationY: SVGAnimatedNumber;
	setStdDeviation(stdDeviationX: number, stdDeviationY: number): void;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEDropShadowElementConstructor extends Function {
	readonly prototype: SVGFEDropShadowElement;
}

export interface SVGFEFloodElement extends SVGElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEFloodElementConstructor extends Function {
	readonly prototype: SVGFEFloodElement;
}

export interface SVGFEGaussianBlurElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly stdDeviationX: SVGAnimatedNumber;
	readonly stdDeviationY: SVGAnimatedNumber;
	readonly edgeMode?: SVGAnimatedEnumeration;
	setStdDeviation(stdDeviationX: number, stdDeviationY: number): void;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEGaussianBlurElementConstructor extends Function {
	readonly prototype: SVGFEGaussianBlurElement;
}

export interface SVGFEImageElement extends SVGElement {
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
	readonly crossOrigin?: SVGAnimatedString;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
	readonly href: SVGAnimatedString;
}

export interface SVGFEImageElementConstructor extends Function {
	readonly prototype: SVGFEImageElement;
}

