//! The parity suite's cases of what only an output that starts a child itself can set up in it
//! before its program runs: code run in the child, its supplementary groups, process group and
//! root directory.

#![feature(process_chroot, setgroups)]

pub mod child_setup;
