// The `BufWriter` namespace: exactly the functions and records generated code reaches through it.
export {
	bufferBufWriter as buffer,
	BufWriterWrite as Write,
	bufWriterSeek as Seek,
	capacityBufWriter as capacity,
	debugBufWriter as Debug,
	dropBufWriter as flushOnDrop,
	getMutRefBufWriter as getMutRef,
	getRefBufWriter as getRef,
	intoInnerBufWriter as intoInner,
	intoPartsBufWriter as intoParts,
	newBufWriter as new,
	withCapacityBufWriter as withCapacity,
} from "../buffered/writer.ts";
