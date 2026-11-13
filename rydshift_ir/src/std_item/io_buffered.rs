//! Buffered io: `BufReader`, `BufWriter` and `LineWriter`, what they hold and lend, and the errors
//! a writer given back reports.

parsed_items! {
    /// A function of `BufReader`, `BufWriter`, `LineWriter`, `IntoInnerError` or `WriterPanicked`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum BufferedFunction {
        ReaderNew = "alloc::io::buffered::bufreader::BufReader::new",
        ReaderWithCapacity = "alloc::io::buffered::bufreader::BufReader::with_capacity",
        ReaderGetRef = "alloc::io::buffered::bufreader::BufReader::get_ref",
        ReaderGetMut = "alloc::io::buffered::bufreader::BufReader::get_mut",
        ReaderBuffer = "alloc::io::buffered::bufreader::BufReader::buffer",
        ReaderCapacity = "alloc::io::buffered::bufreader::BufReader::capacity",
        ReaderIntoInner = "alloc::io::buffered::bufreader::BufReader::into_inner",
        ReaderSeekRelative = "alloc::io::buffered::bufreader::BufReader::seek_relative",
        /// Unstable (`bufreader_peek`).
        ReaderPeek = "alloc::io::buffered::bufreader::BufReader::peek",
        WriterNew = "alloc::io::buffered::bufwriter::BufWriter::new",
        WriterWithCapacity = "alloc::io::buffered::bufwriter::BufWriter::with_capacity",
        WriterIntoInner = "alloc::io::buffered::bufwriter::BufWriter::into_inner",
        WriterIntoParts = "alloc::io::buffered::bufwriter::BufWriter::into_parts",
        WriterGetRef = "alloc::io::buffered::bufwriter::BufWriter::get_ref",
        WriterGetMut = "alloc::io::buffered::bufwriter::BufWriter::get_mut",
        WriterBuffer = "alloc::io::buffered::bufwriter::BufWriter::buffer",
        WriterCapacity = "alloc::io::buffered::bufwriter::BufWriter::capacity",
        LineWriterNew = "alloc::io::buffered::linewriter::LineWriter::new",
        LineWriterWithCapacity = "alloc::io::buffered::linewriter::LineWriter::with_capacity",
        LineWriterGetRef = "alloc::io::buffered::linewriter::LineWriter::get_ref",
        LineWriterGetMut = "alloc::io::buffered::linewriter::LineWriter::get_mut",
        LineWriterIntoInner = "alloc::io::buffered::linewriter::LineWriter::into_inner",
        IntoInnerErrorError = "alloc::io::buffered::IntoInnerError::error",
        IntoInnerErrorIntoInner = "alloc::io::buffered::IntoInnerError::into_inner",
        IntoInnerErrorIntoError = "alloc::io::buffered::IntoInnerError::into_error",
        IntoInnerErrorIntoParts = "alloc::io::buffered::IntoInnerError::into_parts",
        WriterPanickedIntoInner = "alloc::io::buffered::bufwriter::WriterPanicked::into_inner",
    }
}

impl BufferedFunction {
    /// Whether the function makes a writer, which is handed the record of the writer it wraps:
    /// its drop flushes through it.
    pub const fn makes_writer(self) -> bool {
        matches!(
            self,
            Self::WriterNew
                | Self::WriterWithCapacity
                | Self::LineWriterNew
                | Self::LineWriterWithCapacity
        )
    }
}
