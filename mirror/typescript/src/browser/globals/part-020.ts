// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { SVGAnimatedEnumeration, SVGAnimatedLength, SVGAnimatedNumber, SVGAnimatedRect, SVGAnimatedString, SVGElement, SVGGraphicsElement } from "./part-018.ts";
import type { SVGAnimatedPreserveAspectRatio, SVGAnimatedTransformList } from "./part-019.ts";
import type { Event } from "./part-021.ts";
import type { DOMTokenList } from "./part-023.ts";
import type { VideoFrame } from "./part-027.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { ImageBitmap, ImageData } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { PredefinedColorSpace } from "./part-050.ts";
import type { URLPatternInit, URLPatternOptions, URLPatternResult, WebGLContextAttributes } from "./part-054.ts";
import type { WebGLContextEventInit } from "./part-055.ts";

export interface SVGGradientElement extends SVGElement {
	readonly gradientUnits: SVGAnimatedEnumeration;
	readonly gradientTransform: SVGAnimatedTransformList;
	readonly spreadMethod: SVGAnimatedEnumeration;
	readonly href: SVGAnimatedString;
}

export interface SVGGradientElementConstructor extends Function {
	readonly prototype: SVGGradientElement;
}

export interface SVGLinearGradientElement extends SVGGradientElement {
	readonly x1: SVGAnimatedLength;
	readonly y1: SVGAnimatedLength;
	readonly x2: SVGAnimatedLength;
	readonly y2: SVGAnimatedLength;
}

export interface SVGLinearGradientElementConstructor extends Function {
	readonly prototype: SVGLinearGradientElement;
}

export interface SVGRadialGradientElement extends SVGGradientElement {
	readonly cx: SVGAnimatedLength;
	readonly cy: SVGAnimatedLength;
	readonly r: SVGAnimatedLength;
	readonly fx: SVGAnimatedLength;
	readonly fy: SVGAnimatedLength;
	readonly fr: SVGAnimatedLength;
}

export interface SVGRadialGradientElementConstructor extends Function {
	readonly prototype: SVGRadialGradientElement;
}

export interface SVGStopElement extends SVGElement {
	readonly offset: SVGAnimatedNumber;
}

export interface SVGStopElementConstructor extends Function {
	readonly prototype: SVGStopElement;
}

export interface SVGPatternElement extends SVGElement {
	readonly patternUnits: SVGAnimatedEnumeration;
	readonly patternContentUnits: SVGAnimatedEnumeration;
	readonly patternTransform: SVGAnimatedTransformList;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
	readonly href: SVGAnimatedString;
}

export interface SVGPatternElementConstructor extends Function {
	readonly prototype: SVGPatternElement;
}

export interface SVGScriptElement extends SVGElement {
	type: string;
	crossOrigin?: string | null;
	readonly href: SVGAnimatedString;
}

export interface SVGScriptElementConstructor extends Function {
	readonly prototype: SVGScriptElement;
}

export interface SVGAElement extends SVGGraphicsElement {
	readonly target: SVGAnimatedString;
	download?: string;
	ping?: string;
	rel?: string;
	readonly relList?: DOMTokenList;
	referrerPolicy?: string;
	readonly href: SVGAnimatedString;
	readonly origin?: string;
	protocol?: string;
	username?: string;
	password?: string;
	host?: string;
	hostname?: string;
	port?: string;
	pathname?: string;
	search?: string;
	hash?: string;
	hreflang?: string;
	type?: string;
}

export interface SVGAElementConstructor extends Function {
	readonly prototype: SVGAElement;
}

export interface SVGViewElement extends SVGElement {
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
}

export interface SVGViewElementConstructor extends Function {
	readonly prototype: SVGViewElement;
}

export interface WebGLObject {

}

export interface WebGLObjectConstructor extends Function {
	readonly prototype: WebGLObject;
}

export interface WebGLBuffer extends WebGLObject {

}

export interface WebGLBufferConstructor extends Function {
	readonly prototype: WebGLBuffer;
}

export interface WebGLFramebuffer extends WebGLObject {

}

export interface WebGLFramebufferConstructor extends Function {
	readonly prototype: WebGLFramebuffer;
}

export interface WebGLProgram extends WebGLObject {

}

export interface WebGLProgramConstructor extends Function {
	readonly prototype: WebGLProgram;
}

export interface WebGLRenderbuffer extends WebGLObject {

}

export interface WebGLRenderbufferConstructor extends Function {
	readonly prototype: WebGLRenderbuffer;
}

export interface WebGLShader extends WebGLObject {

}

export interface WebGLShaderConstructor extends Function {
	readonly prototype: WebGLShader;
}

export interface WebGLTexture extends WebGLObject {

}

export interface WebGLTextureConstructor extends Function {
	readonly prototype: WebGLTexture;
}

export interface WebGLUniformLocation {

}

export interface WebGLUniformLocationConstructor extends Function {
	readonly prototype: WebGLUniformLocation;
}

export interface WebGLActiveInfo {
	readonly size: number;
	readonly type: number;
	readonly name: string;
}

export interface WebGLActiveInfoConstructor extends Function {
	readonly prototype: WebGLActiveInfo;
}

export interface WebGLShaderPrecisionFormat {
	readonly rangeMin: number;
	readonly rangeMax: number;
	readonly precision: number;
}

export interface WebGLShaderPrecisionFormatConstructor extends Function {
	readonly prototype: WebGLShaderPrecisionFormat;
}

export interface WebGLRenderingContext {
	makeXRCompatible?(): Promise<void>;
	readonly canvas: HTMLCanvasElement | OffscreenCanvas;
	readonly drawingBufferWidth: number;
	readonly drawingBufferHeight: number;
	readonly drawingBufferFormat?: number;
	drawingBufferColorSpace?: PredefinedColorSpace;
	unpackColorSpace?: PredefinedColorSpace;
	getContextAttributes(): WebGLContextAttributes | null;
	isContextLost(): boolean;
	getSupportedExtensions(): Iterable<string> | null;
	getExtension(name: string): unknown;
	drawingBufferStorage?(sizedFormat: number, width: number, height: number): void;
	activeTexture(texture: number): void;
	attachShader(program: WebGLProgram, shader: WebGLShader): void;
	bindAttribLocation(program: WebGLProgram, index: number, name: string): void;
	bindBuffer(target: number, buffer: WebGLBuffer | null): void;
	bindFramebuffer(target: number, framebuffer: WebGLFramebuffer | null): void;
	bindRenderbuffer(target: number, renderbuffer: WebGLRenderbuffer | null): void;
	bindTexture(target: number, texture: WebGLTexture | null): void;
	blendColor(red: number, green: number, blue: number, alpha: number): void;
	blendEquation(mode: number): void;
	blendEquationSeparate(modeRGB: number, modeAlpha: number): void;
	blendFunc(sfactor: number, dfactor: number): void;
	blendFuncSeparate(srcRGB: number, dstRGB: number, srcAlpha: number, dstAlpha: number): void;
	checkFramebufferStatus(target: number): number;
	clear(mask: number): void;
	clearColor(red: number, green: number, blue: number, alpha: number): void;
	clearDepth(depth: number): void;
	clearStencil(s: number): void;
	colorMask(red: boolean, green: boolean, blue: boolean, alpha: boolean): void;
	compileShader(shader: WebGLShader): void;
	copyTexImage2D(target: number, level: number, internalformat: number, x: number, y: number, width: number, height: number, border: number): void;
	copyTexSubImage2D(target: number, level: number, xoffset: number, yoffset: number, x: number, y: number, width: number, height: number): void;
	createBuffer(): WebGLBuffer;
	createFramebuffer(): WebGLFramebuffer;
	createProgram(): WebGLProgram;
	createRenderbuffer(): WebGLRenderbuffer;
	createShader(type: number): WebGLShader | null;
	createTexture(): WebGLTexture;
	cullFace(mode: number): void;
	deleteBuffer(buffer: WebGLBuffer | null): void;
	deleteFramebuffer(framebuffer: WebGLFramebuffer | null): void;
	deleteProgram(program: WebGLProgram | null): void;
	deleteRenderbuffer(renderbuffer: WebGLRenderbuffer | null): void;
	deleteShader(shader: WebGLShader | null): void;
	deleteTexture(texture: WebGLTexture | null): void;
	depthFunc(func: number): void;
	depthMask(flag: boolean): void;
	depthRange(zNear: number, zFar: number): void;
	detachShader(program: WebGLProgram, shader: WebGLShader): void;
	disable(cap: number): void;
	disableVertexAttribArray(index: number): void;
	drawArrays(mode: number, first: number, count: number): void;
	drawElements(mode: number, count: number, type: number, offset: number): void;
	enable(cap: number): void;
	enableVertexAttribArray(index: number): void;
	finish(): void;
	flush(): void;
	framebufferRenderbuffer(target: number, attachment: number, renderbuffertarget: number, renderbuffer: WebGLRenderbuffer | null): void;
	framebufferTexture2D(target: number, attachment: number, textarget: number, texture: WebGLTexture | null, level: number): void;
	frontFace(mode: number): void;
	generateMipmap(target: number): void;
	getActiveAttrib(program: WebGLProgram, index: number): WebGLActiveInfo | null;
	getActiveUniform(program: WebGLProgram, index: number): WebGLActiveInfo | null;
	getAttachedShaders(program: WebGLProgram): Iterable<WebGLShader> | null;
	getAttribLocation(program: WebGLProgram, name: string): number;
	getBufferParameter(target: number, pname: number): unknown;
	getParameter(pname: number): unknown;
	getError(): number;
	getFramebufferAttachmentParameter(target: number, attachment: number, pname: number): unknown;
	getProgramParameter(program: WebGLProgram, pname: number): unknown;
	getProgramInfoLog(program: WebGLProgram): string | null;
	getRenderbufferParameter(target: number, pname: number): unknown;
	getShaderParameter(shader: WebGLShader, pname: number): unknown;
	getShaderPrecisionFormat(shadertype: number, precisiontype: number): WebGLShaderPrecisionFormat | null;
	getShaderInfoLog(shader: WebGLShader): string | null;
	getShaderSource(shader: WebGLShader): string | null;
	getTexParameter(target: number, pname: number): unknown;
	getUniform(program: WebGLProgram, location: WebGLUniformLocation): unknown;
	getUniformLocation(program: WebGLProgram, name: string): WebGLUniformLocation | null;
	getVertexAttrib(index: number, pname: number): unknown;
	getVertexAttribOffset(index: number, pname: number): number;
	hint(target: number, mode: number): void;
	isBuffer(buffer: WebGLBuffer | null): boolean;
	isEnabled(cap: number): boolean;
	isFramebuffer(framebuffer: WebGLFramebuffer | null): boolean;
	isProgram(program: WebGLProgram | null): boolean;
	isRenderbuffer(renderbuffer: WebGLRenderbuffer | null): boolean;
	isShader(shader: WebGLShader | null): boolean;
	isTexture(texture: WebGLTexture | null): boolean;
	lineWidth(width: number): void;
	linkProgram(program: WebGLProgram): void;
	pixelStorei(pname: number, param: number): void;
	polygonOffset(factor: number, units: number): void;
	renderbufferStorage(target: number, internalformat: number, width: number, height: number): void;
	sampleCoverage(value: number, invert: boolean): void;
	scissor(x: number, y: number, width: number, height: number): void;
	shaderSource(shader: WebGLShader, source: string): void;
	stencilFunc(func: number, ref: number, mask: number): void;
	stencilFuncSeparate(face: number, func: number, ref: number, mask: number): void;
	stencilMask(mask: number): void;
	stencilMaskSeparate(face: number, mask: number): void;
	stencilOp(fail: number, zfail: number, zpass: number): void;
	stencilOpSeparate(face: number, fail: number, zfail: number, zpass: number): void;
	texParameterf(target: number, pname: number, param: number): void;
	texParameteri(target: number, pname: number, param: number): void;
	uniform1f(location: WebGLUniformLocation | null, x: number): void;
	uniform2f(location: WebGLUniformLocation | null, x: number, y: number): void;
	uniform3f(location: WebGLUniformLocation | null, x: number, y: number, z: number): void;
	uniform4f(location: WebGLUniformLocation | null, x: number, y: number, z: number, w: number): void;
	uniform1i(location: WebGLUniformLocation | null, x: number): void;
	uniform2i(location: WebGLUniformLocation | null, x: number, y: number): void;
	uniform3i(location: WebGLUniformLocation | null, x: number, y: number, z: number): void;
	uniform4i(location: WebGLUniformLocation | null, x: number, y: number, z: number, w: number): void;
	useProgram(program: WebGLProgram | null): void;
	validateProgram(program: WebGLProgram): void;
	vertexAttrib1f(index: number, x: number): void;
	vertexAttrib2f(index: number, x: number, y: number): void;
	vertexAttrib3f(index: number, x: number, y: number, z: number): void;
	vertexAttrib4f(index: number, x: number, y: number, z: number, w: number): void;
	vertexAttrib1fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttrib2fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttrib3fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttrib4fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttribPointer(index: number, size: number, type: number, normalized: boolean, stride: number, offset: number): void;
	viewport(x: number, y: number, width: number, height: number): void;
	bufferData(target: number, size: number, usage: number): void;
	bufferData(target: number, data: ArrayBufferLike | ArrayBufferView | null, usage: number): void;
	bufferSubData(target: number, offset: number, data: ArrayBufferLike | ArrayBufferView): void;
	compressedTexImage2D(target: number, level: number, internalformat: number, width: number, height: number, border: number, data: ArrayBufferView): void;
	compressedTexSubImage2D(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, data: ArrayBufferView): void;
	readPixels(x: number, y: number, width: number, height: number, format: number, type: number, pixels: ArrayBufferView | null): void;
	texImage2D?(target: number, level: number, internalformat: number, width: number, height: number, border: number, format: number, type: number, pixels: ArrayBufferView | null): void;
	texImage2D?(target: number, level: number, internalformat: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, type: number, pixels: ArrayBufferView | null): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	uniform1fv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform2fv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform3fv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform4fv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform1iv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform2iv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform3iv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniform4iv(location: WebGLUniformLocation | null, v: unknown | Iterable<number>): void;
	uniformMatrix2fv(location: WebGLUniformLocation | null, transpose: boolean, value: unknown | Iterable<number>): void;
	uniformMatrix3fv(location: WebGLUniformLocation | null, transpose: boolean, value: unknown | Iterable<number>): void;
	uniformMatrix4fv(location: WebGLUniformLocation | null, transpose: boolean, value: unknown | Iterable<number>): void;
}

export interface WebGLRenderingContextConstructor extends Function {
	readonly prototype: WebGLRenderingContext;
}

export interface WebGLContextEvent extends Event {
	readonly statusMessage: string;
}

export interface WebGLContextEventConstructor extends Function {
	new (type: string, eventInit?: WebGLContextEventInit): WebGLContextEvent;
	readonly prototype: WebGLContextEvent;
}

export interface URLPattern {
	test(input?: string | URL | URLPatternInit, baseURL?: string | URL): boolean;
	exec(input?: string | URL | URLPatternInit, baseURL?: string | URL): URLPatternResult | null;
	readonly protocol: string;
	readonly username: string;
	readonly password: string;
	readonly hostname: string;
	readonly port: string;
	readonly pathname: string;
	readonly search: string;
	readonly hash: string;
	readonly hasRegExpGroups?: boolean;
}

export interface URLPatternConstructor extends Function {
	new (input: string | URL | URLPatternInit, baseURL: string | URL, options?: URLPatternOptions): URLPattern;
	new (input?: string | URL | URLPatternInit, options?: URLPatternOptions): URLPattern;
	readonly prototype: URLPattern;
}

