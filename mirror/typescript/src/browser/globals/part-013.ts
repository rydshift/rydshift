// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob, File } from "./part-000.ts";
import type { SVGAnimatedEnumeration, SVGAnimatedInteger, SVGAnimatedLength, SVGAnimatedNumber, SVGAnimatedString, SVGElement } from "./part-001.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { HTMLElement } from "./part-014.ts";
import type { WritableStream } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { DOMException } from "./part-035.ts";
import type { ActivationBlockersMixinBlockerReason } from "./part-039.ts";
import type { DOMMatrixInit, DOMPointInit, DOMRectInit } from "./part-042.ts";
import type { FileSystemCreateWritableOptions, FileSystemGetDirectoryOptions, FileSystemGetFileOptions, FileSystemHandleKind, FileSystemHandlePermissionDescriptor, FileSystemReadWriteOptions, FileSystemRemoveOptions } from "./part-043.ts";
import type { GamepadEffectParameters, GamepadEventInit, GamepadHand, GamepadHapticEffectType, GamepadHapticsResult, GamepadMappingType } from "./part-045.ts";
import type { PermissionState, PositionOptions } from "./part-050.ts";
import type { SensorErrorEventInit } from "./part-052.ts";
import type { WriteParams } from "./part-055.ts";

export interface SVGFEMergeElement extends SVGElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEMergeElementConstructor extends Function {
	readonly prototype: SVGFEMergeElement;
}

export interface SVGFEMergeNodeElement extends SVGElement {
	readonly in1: SVGAnimatedString;
}

export interface SVGFEMergeNodeElementConstructor extends Function {
	readonly prototype: SVGFEMergeNodeElement;
}

export interface SVGFEMorphologyElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly operator: SVGAnimatedEnumeration;
	readonly radiusX: SVGAnimatedNumber;
	readonly radiusY: SVGAnimatedNumber;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEMorphologyElementConstructor extends Function {
	readonly prototype: SVGFEMorphologyElement;
}

export interface SVGFEOffsetElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly dx: SVGAnimatedNumber;
	readonly dy: SVGAnimatedNumber;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFEOffsetElementConstructor extends Function {
	readonly prototype: SVGFEOffsetElement;
}

export interface SVGFESpecularLightingElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly surfaceScale: SVGAnimatedNumber;
	readonly specularConstant: SVGAnimatedNumber;
	readonly specularExponent: SVGAnimatedNumber;
	readonly kernelUnitLengthX: SVGAnimatedNumber;
	readonly kernelUnitLengthY: SVGAnimatedNumber;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFESpecularLightingElementConstructor extends Function {
	readonly prototype: SVGFESpecularLightingElement;
}

export interface SVGFETileElement extends SVGElement {
	readonly in1: SVGAnimatedString;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFETileElementConstructor extends Function {
	readonly prototype: SVGFETileElement;
}

export interface SVGFETurbulenceElement extends SVGElement {
	readonly baseFrequencyX: SVGAnimatedNumber;
	readonly baseFrequencyY: SVGAnimatedNumber;
	readonly numOctaves: SVGAnimatedInteger;
	readonly seed: SVGAnimatedNumber;
	readonly stitchTiles: SVGAnimatedEnumeration;
	readonly type: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFETurbulenceElementConstructor extends Function {
	readonly prototype: SVGFETurbulenceElement;
}

export interface FileSystemHandle {
	readonly kind: FileSystemHandleKind;
	readonly name: string;
	isSameEntry(other: FileSystemHandle): Promise<boolean>;
	queryPermission?(descriptor?: FileSystemHandlePermissionDescriptor): Promise<PermissionState>;
	requestPermission?(descriptor?: FileSystemHandlePermissionDescriptor): Promise<PermissionState>;
}

export interface FileSystemHandleConstructor extends Function {
	readonly prototype: FileSystemHandle;
}

export interface FileSystemFileHandle extends FileSystemHandle {
	getFile(): Promise<File>;
	createWritable?(options?: FileSystemCreateWritableOptions): Promise<FileSystemWritableFileStream>;
}

export interface FileSystemFileHandleConstructor extends Function {
	readonly prototype: FileSystemFileHandle;
}

export interface FileSystemDirectoryHandle extends FileSystemHandle {
	getFileHandle(name: string | URL, options?: FileSystemGetFileOptions): Promise<FileSystemFileHandle>;
	getDirectoryHandle(name: string | URL, options?: FileSystemGetDirectoryOptions): Promise<FileSystemDirectoryHandle>;
	removeEntry(name: string | URL, options?: FileSystemRemoveOptions): Promise<void>;
	resolve(possibleDescendant: FileSystemHandle): Promise<Iterable<string> | null>;
}

export interface FileSystemDirectoryHandleConstructor extends Function {
	readonly prototype: FileSystemDirectoryHandle;
}

export interface FileSystemWritableFileStream extends WritableStream {
	write(data: ArrayBuffer | ArrayBufferView | Blob | string | URL | WriteParams): Promise<void>;
	seek(position: number): Promise<void>;
	truncate(size: number): Promise<void>;
}

export interface FileSystemWritableFileStreamConstructor extends Function {
	readonly prototype: FileSystemWritableFileStream;
}

export interface FileSystemSyncAccessHandle {
	read(buffer: ArrayBufferLike | ArrayBufferView, options?: FileSystemReadWriteOptions): number;
	write(buffer: ArrayBufferLike | ArrayBufferView, options?: FileSystemReadWriteOptions): number;
	truncate(newSize: number): void;
	getSize(): number;
	flush(): void;
	close(): void;
}

export interface FileSystemSyncAccessHandleConstructor extends Function {
	readonly prototype: FileSystemSyncAccessHandle;
}

export interface Gamepad {
	readonly id: string;
	readonly index: number;
	readonly connected: boolean;
	readonly timestamp: number;
	readonly mapping: GamepadMappingType;
	readonly axes: Iterable<number>;
	readonly buttons: Iterable<GamepadButton>;
	readonly vibrationActuator?: GamepadHapticActuator;
	readonly hand?: GamepadHand;
	readonly hapticActuators?: Iterable<GamepadHapticActuator>;
	readonly pose?: GamepadPose | null;
}

export interface GamepadConstructor extends Function {
	readonly prototype: Gamepad;
}

export interface GamepadButton {
	readonly pressed: boolean;
	readonly touched?: boolean;
	readonly value: number;
}

export interface GamepadButtonConstructor extends Function {
	readonly prototype: GamepadButton;
}

export interface GamepadHapticActuator {
	readonly effects?: Iterable<GamepadHapticEffectType>;
	playEffect?(type: GamepadHapticEffectType, params?: GamepadEffectParameters): Promise<GamepadHapticsResult>;
	reset?(): Promise<GamepadHapticsResult>;
	pulse?(value: number, duration: number): Promise<boolean>;
}

export interface GamepadHapticActuatorConstructor extends Function {
	readonly prototype: GamepadHapticActuator;
}

export interface GamepadEvent extends Event {
	readonly gamepad: Gamepad;
}

export interface GamepadEventConstructor extends Function {
	new (type: string, eventInitDict?: GamepadEventInit): GamepadEvent;
	readonly prototype: GamepadEvent;
}

export interface GamepadPose {
	readonly hasOrientation: boolean;
	readonly hasPosition: boolean;
	readonly position: unknown;
	readonly linearVelocity: unknown;
	readonly linearAcceleration: unknown;
	readonly orientation: unknown;
	readonly angularVelocity: unknown;
	readonly angularAcceleration: unknown;
}

export interface GamepadPoseConstructor extends Function {
	readonly prototype: GamepadPose;
}

export interface Sensor extends EventTarget {
	readonly activated: boolean;
	readonly hasReading: boolean;
	readonly timestamp: number | null;
	start(): void;
	stop(): void;
	onreading: unknown;
	onactivate: unknown;
	onerror: unknown;
}

export interface SensorConstructor extends Function {
	readonly prototype: Sensor;
}

export interface SensorErrorEvent extends Event {
	readonly error: DOMException;
}

export interface SensorErrorEventConstructor extends Function {
	new (type: string, errorEventInitDict: SensorErrorEventInit): SensorErrorEvent;
	readonly prototype: SensorErrorEvent;
}

export interface Geolocation {
	getCurrentPosition(successCallback: Function, errorCallback?: Function | null, options?: PositionOptions): void;
	watchPosition(successCallback: Function, errorCallback?: Function | null, options?: PositionOptions): number;
	clearWatch(watchId: number): void;
}

export interface GeolocationConstructor extends Function {
	readonly prototype: Geolocation;
}

export interface GeolocationPosition {
	readonly coords: GeolocationCoordinates;
	readonly timestamp: number;
	toJSON?(): unknown;
}

export interface GeolocationPositionConstructor extends Function {
	readonly prototype: GeolocationPosition;
}

export interface GeolocationCoordinates {
	readonly accuracy: number;
	readonly latitude: number;
	readonly longitude: number;
	readonly altitude: number | null;
	readonly altitudeAccuracy: number | null;
	readonly heading: number | null;
	readonly speed: number | null;
	toJSON?(): unknown;
}

export interface GeolocationCoordinatesConstructor extends Function {
	readonly prototype: GeolocationCoordinates;
}

export interface GeolocationPositionError {
	readonly code: number;
	readonly message: string;
}

export interface GeolocationPositionErrorConstructor extends Function {
	readonly prototype: GeolocationPositionError;
}

export interface HTMLGeolocationElement extends HTMLElement {
	readonly position: GeolocationPosition | null;
	readonly error: GeolocationPositionError | null;
	autolocate: boolean;
	watch: boolean;
	onlocation: unknown;
	readonly isValid: boolean;
	readonly invalidReason: ActivationBlockersMixinBlockerReason;
	onvalidationstatuschange: unknown;
	readonly initialPermissionStatus: PermissionState;
	readonly permissionStatus: PermissionState;
	onpromptaction: unknown;
	onpromptdismiss: unknown;
}

export interface HTMLGeolocationElementConstructor extends Function {
	readonly prototype: HTMLGeolocationElement;
}

export interface DOMPointReadOnly {
	readonly x: number;
	readonly y: number;
	readonly z: number;
	readonly w: number;
	matrixTransform(matrix?: DOMMatrixInit): DOMPoint;
	toJSON(): unknown;
}

export interface DOMPointReadOnlyConstructor extends Function {
	new (x?: number, y?: number, z?: number, w?: number): DOMPointReadOnly;
	readonly prototype: DOMPointReadOnly;
	fromPoint(other?: DOMPointInit): DOMPointReadOnly;
}

export interface DOMPoint extends Omit<DOMPointReadOnly, "x" | "y" | "z" | "w"> {
	x: number;
	y: number;
	z: number;
	w: number;
}

export interface DOMPointConstructor extends Function {
	new (x?: number, y?: number, z?: number, w?: number): DOMPoint;
	readonly prototype: DOMPoint;
	fromPoint(other?: DOMPointInit): DOMPoint;
}

export interface DOMRectReadOnly {
	readonly x: number;
	readonly y: number;
	readonly width: number;
	readonly height: number;
	readonly top: number;
	readonly right: number;
	readonly bottom: number;
	readonly left: number;
	toJSON(): unknown;
}

export interface DOMRectReadOnlyConstructor extends Function {
	new (x?: number, y?: number, width?: number, height?: number): DOMRectReadOnly;
	readonly prototype: DOMRectReadOnly;
	fromRect(other?: DOMRectInit): DOMRectReadOnly;
}

export interface DOMRect extends Omit<DOMRectReadOnly, "x" | "y" | "width" | "height"> {
	x: number;
	y: number;
	width: number;
	height: number;
}

export interface DOMRectConstructor extends Function {
	new (x?: number, y?: number, width?: number, height?: number): DOMRect;
	readonly prototype: DOMRect;
	fromRect(other?: DOMRectInit): DOMRect;
}

