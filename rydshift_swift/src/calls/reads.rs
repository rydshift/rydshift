//! The adapters a reader is made into: `Read::bytes`, `take` and `chain`, and `BufRead::lines`
//! and `split`, each the runtime's, handed the witness of the reader's impl where it reads
//! through it.

use rydshift_ir::call::Call;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io::{BufReadMethod, IoReadMethod};
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::{Reading, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn read_adapter(
        &mut self,
        method: StdTraitMethodName,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(reader) = values.next() else {
            self.module
                .error(span, "rydshift: an adapter of a reader without its reader");
            return None;
        };
        let reading = |reading: Reading| Runtime::Reading(reading).value();
        let witness = |lowering: &Self| {
            let Some(proof) = call.proofs.first() else {
                lowering.module.error(
                    span,
                    "rydshift: an iterator of a reader without the reader's impl",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                lowering.module.witness_type(proof, span)?,
            ))
        };
        // An iterator of a reader drops the reader as its field, where it has glue.
        let holding = |lowering: &Self, made: SwiftExpression| {
            let Some(held) = arguments.first().map(|reader| &reader.ty) else {
                return Some(made);
            };
            if !lowering.module.has_glue(held, span)? {
                return Some(made);
            }
            Some(
                made.member("droppingReader")
                    .call(vec![lowering.module.dropping_closure(held, span)?]),
            )
        };
        match method {
            // `Bytes::size_hint` is the reader's `SizeHint`, which its type decides.
            StdTraitMethodName::IoRead(IoReadMethod::Bytes) => {
                let Some(held) = arguments.first() else {
                    self.module
                        .error(span, "rydshift: an adapter of a reader without its reader");
                    return None;
                };
                let hinting =
                    SwiftExpression::Metatype(self.module.reader_size_hint(&held.ty, span)?);
                let made = reading(Reading::IoBytes).call(vec![reader, witness(self)?, hinting]);
                holding(self, made)
            }
            StdTraitMethodName::BufRead(BufReadMethod::Lines) => {
                let made = reading(Reading::IoLines).call(vec![reader, witness(self)?]);
                holding(self, made)
            }
            StdTraitMethodName::BufRead(BufReadMethod::Split) => {
                let made = reading(Reading::IoSplit).call(
                    std::iter::once(reader)
                        .chain([witness(self)?])
                        .chain(values)
                        .collect(),
                );
                holding(self, made)
            }
            // A read into a buffer's cursor is its witness's, through `witnessed_call`.
            StdTraitMethodName::IoRead(IoReadMethod::ReadBuf | IoReadMethod::ReadBufExact) => {
                self.module.error(
                    span,
                    "rydshift: a read into a buffer's cursor without the reader's impl",
                );
                None
            }
            StdTraitMethodName::IoRead(IoReadMethod::Take) => {
                Some(reading(Reading::IoTake).call(std::iter::once(reader).chain(values).collect()))
            }
            StdTraitMethodName::IoRead(IoReadMethod::Chain) => Some(
                reading(Reading::IoChain).call(std::iter::once(reader).chain(values).collect()),
            ),
            StdTraitMethodName::IoRead(
                IoReadMethod::Read
                | IoReadMethod::ReadExact
                | IoReadMethod::ReadToEnd
                | IoReadMethod::ReadToString
                | IoReadMethod::ReadVectored
                | IoReadMethod::IsReadVectored,
            )
            | StdTraitMethodName::BufRead(
                BufReadMethod::FillBuf
                | BufReadMethod::Consume
                | BufReadMethod::ReadUntil
                | BufReadMethod::SkipUntil
                | BufReadMethod::ReadLine,
            )
            | StdTraitMethodName::Seek(_)
            | StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::Index
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne
            | StdTraitMethodName::Hash
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Hasher(_) => {
                self.module.error(
                    span,
                    "rydshift: a method of reading its witness has reached the adapters",
                );
                None
            }
        }
    }
}
