//! The buffers of vectored io an island lends the program to read into.

use std::boxed::Box;
use std::io::IoSliceMut;
use std::vec::Vec;

use crate::wire::lent_out::lend_io_slices;
use crate::wire::{Decode, Encode, Input, Malformed};

/// What an element views: a run of a buffer, as `(buffer, start, length)`, or bytes of its own.
type View<'bytes> = Result<(u64, u64, u64), &'bytes [u8]>;

/// What the program leaves: each buffer's bytes, then what each element views, as
/// `(buffer, start, length)` or bytes of its own.
fn left(buffers: &[&[u8]], views: &[View<'_>]) -> Vec<u8> {
    let mut left = Vec::new();
    for buffer in buffers {
        assert!(buffer.encode(&mut left).is_ok());
    }
    assert!(u32::try_from(views.len()).is_ok_and(|count| count.encode(&mut left).is_ok()));
    for view in views {
        let written = match view {
            Ok((buffer, start, length)) => buffer
                .encode(&mut left)
                .and_then(|()| start.encode(&mut left))
                .and_then(|()| length.encode(&mut left)),
            Err(bytes) => u64::try_from(buffers.len())
                .map_or(Ok(()), |own| own.encode(&mut left))
                .and_then(|()| bytes.encode(&mut left)),
        };
        assert!(written.is_ok());
    }
    left
}

#[test]
fn the_program_writes_into_the_buffers_and_moves_what_each_views() {
    let mut first = [0_u8; 4];
    let mut second = [9_u8; 3];
    let mut input = Vec::new();
    let handed;
    {
        let mut buffers = [IoSliceMut::new(&mut first), IoSliceMut::new(&mut second)];
        {
            let Ok(mut lent) = lend_io_slices(&mut buffers, &mut input) else {
                panic!("the buffers are lent");
            };
            let mut reading = Input::new(&input);
            handed = (
                u32::decode(&mut reading),
                Box::<[u8]>::decode(&mut reading),
                Box::<[u8]>::decode(&mut reading),
            );
            assert_eq!(reading.finish(), Ok(()));
            // The program reads five bytes, then moves the first buffer past what it filled and
            // swaps in a view of bytes of its own.
            let left = left(&[&[1, 2, 3, 4], &[5, 9, 9]], &[Ok((1, 1, 2)), Err(&[7, 7])]);
            assert_eq!(lent.settle(&mut Input::new(&left)), Ok(()));
        }
        assert_eq!(&*buffers[0], &[9, 9]);
        assert_eq!(&*buffers[1], &[7, 7]);
        buffers[0].fill(6);
    }
    assert_eq!(
        handed,
        (Ok(2), Ok(Box::from([0_u8; 4])), Ok(Box::from([9_u8; 3])))
    );
    assert_eq!(first, [1, 2, 3, 4]);
    assert_eq!(second, [5, 6, 6]);
}

#[test]
fn a_view_past_its_buffer_or_over_another_is_malformed() {
    let refused = |views: &[View<'_>]| {
        let mut first = [0_u8; 4];
        let mut second = [0_u8; 2];
        let mut buffers = [IoSliceMut::new(&mut first), IoSliceMut::new(&mut second)];
        let mut input = Vec::new();
        let Ok(mut lent) = lend_io_slices(&mut buffers, &mut input) else {
            panic!("the buffers are lent");
        };
        let left = left(&[&[0; 4], &[0; 2]], views);
        let settled = lent.settle(&mut Input::new(&left));
        // A place left unsettled aborts as it is dropped, which a test cannot observe.
        std::mem::forget(lent);
        settled
    };
    assert_eq!(
        refused(&[Ok((0, 3, 2)), Ok((1, 0, 2))]),
        Err(Malformed::View)
    );
    assert_eq!(
        refused(&[Ok((0, 0, 3)), Ok((0, 2, 2))]),
        Err(Malformed::View)
    );
    assert_eq!(
        refused(&[Ok((0, 0, 1)), Ok((3, 0, 0))]),
        Err(Malformed::View)
    );
    assert_eq!(refused(&[Ok((0, 0, 2)), Ok((0, 2, 2))]), Ok(()));
    assert_eq!(refused(&[Ok((0, 1, 0)), Ok((0, 1, 0))]), Ok(()));
}

#[test]
fn a_buffer_handed_to_write_is_written_as_the_bytes_it_views() {
    let bytes = *b"gathered";
    let mut handed = Vec::new();
    let mut viewed = Vec::new();
    assert!(
        std::io::IoSlice::new(&bytes[..3])
            .encode(&mut handed)
            .is_ok()
    );
    assert!(bytes[..3].encode(&mut viewed).is_ok());
    assert_eq!(handed, viewed);
}
