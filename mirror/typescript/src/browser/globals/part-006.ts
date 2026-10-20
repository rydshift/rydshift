// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ClipboardItem } from "./part-005.ts";
import type { SVGAnimatedBoolean, SVGAnimatedEnumeration, SVGAnimatedInteger, SVGAnimatedLength, SVGAnimatedNumber, SVGAnimatedNumberList, SVGAnimatedString, SVGElement } from "./part-018.ts";
import type { SVGAnimatedPreserveAspectRatio } from "./part-019.ts";
import type { EventTarget } from "./part-021.ts";
import type { ClipboardUnsanitizedFormats } from "./part-041.ts";

export interface Clipboard extends EventTarget {
	read?(formats?: ClipboardUnsanitizedFormats): Promise<Iterable<ClipboardItem>>;
	readText?(): Promise<string>;
	write?(data: Iterable<ClipboardItem>): Promise<void>;
	writeText(data: string): Promise<void>;
}

export interface ClipboardConstructor extends Function {
	readonly prototype: Clipboard;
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

