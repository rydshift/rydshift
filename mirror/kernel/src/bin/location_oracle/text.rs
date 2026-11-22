use std::ffi::{OsStr, OsString};
use std::io::{
    self, BorrowedBuf, BufRead, BufReader, BufWriter, IoSlice, IoSliceMut, LineWriter, Read, Seek,
    SeekFrom, Write,
};
use std::mem::ManuallyDrop;
use std::path::PathBuf;

use super::record_caught;

/// The oracle field of a text site.
pub(super) fn field(name: &str) -> Option<&'static str> {
    match name {
        "charToDigitRadix" => Some("text.charToDigitRadix"),
        "charFromDigitRadix" => Some("text.charFromDigitRadix"),
        "strSplitAt" => Some("text.strSplitAt"),
        "debugMap" => Some("text.debugMap"),
        "printStdout" => Some("text.printStdout"),
        "printStderr" => Some("text.printStderr"),
        "stringFormat" => Some("text.stringFormat"),
        "stringDisplay" => Some("text.stringDisplay"),
        "debugStructFieldsFinish" => Some("text.debugStructFieldsFinish"),
        "printFormatterError" => Some("text.printFormatterError"),
        "ioWriteAllSlice" => Some("text.ioWriteAllSlice"),
        "ioWriteFmtFormatterError" => Some("text.ioWriteFmtFormatterError"),
        "sliceBufReadConsume" => Some("text.sliceBufReadConsume"),
        "ioTakeLimit" => Some("text.ioTakeLimit"),
        "bufReaderStreamPosition" => Some("text.bufReaderStreamPosition"),
        "ioSliceAdvance" => Some("text.ioSliceAdvance"),
        "ioSliceMutAdvance" => Some("text.ioSliceMutAdvance"),
        "ioSlicesAdvance" => Some("text.ioSlicesAdvance"),
        "ioSlicesMutAdvance" => Some("text.ioSlicesMutAdvance"),
        "ioReadProbe" => Some("text.ioReadProbe"),
        "ioReadBufAdvance" => Some("text.ioReadBufAdvance"),
        "borrowedCursorAppend" => Some("text.borrowedCursorAppend"),
        "borrowedCursorUnfilledBufReplaced" => Some("text.borrowedCursorUnfilledBufReplaced"),
        "ioReadExactSlice" => Some("text.ioReadExactSlice"),
        "bufWriterFlushConsumed" => Some("text.bufWriterFlushConsumed"),
        "lineWriterShimTail" => Some("text.lineWriterShimTail"),
        "bufReaderPeekCapacity" => Some("text.bufReaderPeekCapacity"),
        "pathValidateExtension" => Some("text.pathValidateExtension"),
        "osStringTruncateBoundary" => Some("text.osStringTruncateBoundary"),
        "osStrSplitAtBoundary" => Some("text.osStrSplitAtBoundary"),
        "osStrSliceRange" => Some("text.osStrSliceRange"),
        "osStrSliceStart" => Some("text.osStrSliceStart"),
        "osStrSliceEnd" => Some("text.osStrSliceEnd"),
        "cStrIndexFrom" => Some("text.cStrIndexFrom"),
        _ => None,
    }
}

/// A reader that says it read one byte more than it was handed room for.
struct OverReading;

impl Read for OverReading {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        Ok(buf.len() + 1)
    }
}

/// A writer that says it wrote one byte more than it was handed.
struct OverWriting;

impl Write for OverWriting {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        Ok(buf.len() + 1)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A reader that reads one byte at a time and says it stands at the start whatever it read.
struct Unplaced;

impl Read for Unplaced {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        buf.fill(b'x');
        Ok(buf.len())
    }
}

impl Seek for Unplaced {
    fn seek(&mut self, _from: SeekFrom) -> io::Result<u64> {
        Ok(0)
    }
}

/// The sites of the library's readers.
pub(super) fn record_io_sites() -> io::Result<()> {
    record_caught("sliceBufReadConsume", || {
        let mut bytes: &[u8] = b"x";
        bytes.consume(std::hint::black_box(2));
    })?;
    record_caught("ioTakeLimit", || {
        let mut buffer = [0_u8; 4];
        let _read = OverReading.take(2).read(&mut buffer);
    })?;
    record_caught("bufReaderStreamPosition", || {
        let mut reader = BufReader::with_capacity(4, Unplaced);
        let _filled = reader.fill_buf();
        let _position = reader.stream_position();
    })?;
    record_caught("ioSliceAdvance", || {
        let mut slice = IoSlice::new(b"ab");
        slice.advance(std::hint::black_box(3));
    })?;
    record_caught("ioSliceMutAdvance", || {
        let mut bytes = [0_u8; 2];
        let mut slice = IoSliceMut::new(&mut bytes);
        slice.advance(std::hint::black_box(3));
    })?;
    record_caught("ioSlicesAdvance", || {
        let mut slices = [IoSlice::new(b"ab")];
        let mut bufs: &mut [IoSlice<'_>] = &mut slices;
        IoSlice::advance_slices(&mut bufs, std::hint::black_box(3));
    })?;
    record_caught("ioSlicesMutAdvance", || {
        let mut bytes = [0_u8; 2];
        let mut slices = [IoSliceMut::new(&mut bytes)];
        let mut bufs: &mut [IoSliceMut<'_>] = &mut slices;
        IoSliceMut::advance_slices(&mut bufs, std::hint::black_box(3));
    })?;
    record_caught("ioReadProbe", || {
        let mut bytes = Vec::new();
        let _read = OverReading.read_to_end(&mut bytes);
    })?;
    record_caught("ioReadBufAdvance", || {
        let mut bytes = Vec::with_capacity(64);
        let _read = OverReading.read_to_end(&mut bytes);
    })?;
    record_caught("borrowedCursorAppend", || {
        let mut storage = [0_u8; 1];
        let mut buffer = BorrowedBuf::from(&mut storage[..]);
        buffer.unfilled().append(std::hint::black_box(b"ab"));
    })?;
    record_caught("borrowedCursorUnfilledBufReplaced", || {
        let mut storage = [0_u8; 1];
        let mut buffer = BorrowedBuf::from(&mut storage[..]);
        buffer.unfilled().with_unfilled_buf(|inner| {
            *inner = BorrowedBuf::from(vec![0_u8; 1].leak());
        });
    })?;
    record_caught("ioReadExactSlice", || {
        let mut buffer = [0_u8; 4];
        let _read = OverReading.read_exact(&mut buffer);
    })?;
    // The writer is not dropped: its drop flushes again, which would panic while this unwinds.
    record_caught("bufWriterFlushConsumed", || {
        let mut writer = ManuallyDrop::new(BufWriter::new(OverWriting));
        let _written = writer.write(b"ab");
        let _flushed = writer.flush();
    })?;
    record_caught("lineWriterShimTail", || {
        let mut writer = LineWriter::new(OverWriting);
        let _written = writer.write(b"ab\n");
    })?;
    record_caught("bufReaderPeekCapacity", || {
        let mut reader = BufReader::with_capacity(2, Unplaced);
        let _peeked = reader.peek(std::hint::black_box(3));
    })?;
    record_caught("pathValidateExtension", || {
        let mut path = PathBuf::from("a");
        let _set = path.set_extension(std::hint::black_box("b/c"));
    })?;
    // "é" is two bytes, and the byte between them is no boundary.
    record_caught("osStringTruncateBoundary", || {
        let mut text = OsString::from("é");
        text.truncate(std::hint::black_box(1));
    })?;
    record_caught("osStrSplitAtBoundary", || {
        let _halves = OsStr::new("é").split_at(std::hint::black_box(1));
    })?;
    record_caught("osStrSliceRange", || {
        let _part = OsStr::new("ab").slice_encoded_bytes(std::hint::black_box(3)..);
    })?;
    record_caught("osStrSliceStart", || {
        let _part = OsStr::new("é").slice_encoded_bytes(std::hint::black_box(1)..);
    })?;
    record_caught("osStrSliceEnd", || {
        let _part = OsStr::new("é").slice_encoded_bytes(..std::hint::black_box(1));
    })?;
    // "ab" is three bytes with its nul, and no tail starts past them.
    record_caught("cStrIndexFrom", || {
        let _tail = &c"ab"[std::hint::black_box(3)..];
    })?;
    Ok(())
}
