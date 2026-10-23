// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Event } from "./part-008.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLVideoElement } from "./part-016.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { ImageBitmap, ImageData } from "./part-021.ts";
import type { VideoFrame } from "./part-032.ts";
import type { EncapsulatedBits, EncapsulatedKey } from "./part-043.ts";
import type { ImageDecodeOptions, ImageDecodeResult, ImageDecoderInit, JsonWebKey, KeyFormat, KeyType, KeyUsage } from "./part-046.ts";
import type { PredefinedColorSpace } from "./part-050.ts";
import type { WebGLContextAttributes, WebGLContextEventInit } from "./part-055.ts";

export interface ImageDecoder {
	readonly type: string;
	readonly complete: boolean;
	readonly completed: Promise<void>;
	readonly tracks: ImageTrackList;
	decode(options?: ImageDecodeOptions): Promise<ImageDecodeResult>;
	reset(): void;
	close(): void;
}

export interface ImageDecoderConstructor extends Function {
	new (init: ImageDecoderInit): ImageDecoder;
	readonly prototype: ImageDecoder;
	isTypeSupported(type: string): Promise<boolean>;
}

export interface ImageTrackList {
	readonly ready: Promise<void>;
	readonly length: number;
	readonly selectedIndex: number;
	readonly selectedTrack: ImageTrack | null;
}

export interface ImageTrackListConstructor extends Function {
	readonly prototype: ImageTrackList;
}

export interface ImageTrack {
	readonly animated: boolean;
	readonly frameCount: number;
	readonly repetitionCount: number;
	selected: boolean;
}

export interface ImageTrackConstructor extends Function {
	readonly prototype: ImageTrack;
}

export interface Crypto {
	readonly subtle: SubtleCrypto;
	getRandomValues(array: ArrayBufferView): ArrayBufferView;
	randomUUID(): string;
}

export interface CryptoConstructor extends Function {
	readonly prototype: Crypto;
}

export interface CryptoKey {
	readonly type: KeyType;
	readonly extractable: boolean;
	readonly algorithm: unknown;
	readonly usages: unknown;
}

export interface CryptoKeyConstructor extends Function {
	readonly prototype: CryptoKey;
}

export interface SubtleCrypto {
	encrypt(algorithm: unknown | string, key: CryptoKey, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	decrypt(algorithm: unknown | string, key: CryptoKey, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	sign(algorithm: unknown | string, key: CryptoKey, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	verify(algorithm: unknown | string, key: CryptoKey, signature: ArrayBuffer | ArrayBufferView, data: ArrayBuffer | ArrayBufferView): Promise<boolean>;
	digest(algorithm: unknown | string, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	generateKey(algorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<unknown>;
	deriveKey(algorithm: unknown | string, baseKey: CryptoKey, derivedKeyType: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
	deriveBits(algorithm: unknown | string, baseKey: CryptoKey, length?: number | null): Promise<ArrayBuffer>;
	importKey(format: KeyFormat, keyData: ArrayBuffer | ArrayBufferView | JsonWebKey, algorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
	exportKey(format: KeyFormat, key: CryptoKey): Promise<unknown>;
	wrapKey(format: KeyFormat, key: CryptoKey, wrappingKey: CryptoKey, wrapAlgorithm: unknown | string): Promise<ArrayBuffer>;
	unwrapKey(format: KeyFormat, wrappedKey: ArrayBuffer | ArrayBufferView, unwrappingKey: CryptoKey, unwrapAlgorithm: unknown | string, unwrappedKeyAlgorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
	encapsulateKey?(encapsulationAlgorithm: unknown | string, encapsulationKey: CryptoKey, sharedKeyAlgorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<EncapsulatedKey>;
	encapsulateBits?(encapsulationAlgorithm: unknown | string, encapsulationKey: CryptoKey): Promise<EncapsulatedBits>;
	decapsulateKey?(decapsulationAlgorithm: unknown | string, decapsulationKey: CryptoKey, ciphertext: ArrayBuffer | ArrayBufferView, sharedKeyAlgorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
	decapsulateBits?(decapsulationAlgorithm: unknown | string, decapsulationKey: CryptoKey, ciphertext: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	getPublicKey?(key: CryptoKey, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
}

export interface SubtleCryptoConstructor extends Function {
	readonly prototype: SubtleCrypto;
	supports?(operation: string, algorithm: unknown | string, length?: number | null): boolean;
	supports?(operation: string, algorithm: unknown | string, additionalAlgorithm: unknown | string): boolean;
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
	makeXRCompatible?(): Promise<void>;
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

export interface WebGLQuery extends WebGLObject {

}

export interface WebGLQueryConstructor extends Function {
	readonly prototype: WebGLQuery;
}

export interface WebGLSampler extends WebGLObject {

}

export interface WebGLSamplerConstructor extends Function {
	readonly prototype: WebGLSampler;
}

export interface WebGLSync extends WebGLObject {

}

export interface WebGLSyncConstructor extends Function {
	readonly prototype: WebGLSync;
}

export interface WebGLTransformFeedback extends WebGLObject {

}

export interface WebGLTransformFeedbackConstructor extends Function {
	readonly prototype: WebGLTransformFeedback;
}

export interface WebGLVertexArrayObject extends WebGLObject {

}

export interface WebGLVertexArrayObjectConstructor extends Function {
	readonly prototype: WebGLVertexArrayObject;
}

