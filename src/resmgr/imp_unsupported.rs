//! Every target except QNX 8.0 aarch64le: resource managers are not
//! available (bindings are generated and verified for aarch64le only).

use super::Device;
use crate::error::{Errno, Result};
use std::marker::PhantomData;

pub(super) struct Registration<D: Device> {
    _device: PhantomData<D>,
}

impl<D: Device> Registration<D> {
    pub(super) fn attach(_path: &str, _perms: u32, _allow_self: bool, _device: D) -> Result<Self> {
        Err(Errno::new(libc::ENOSYS))
    }

    pub(super) fn run_once(&mut self) -> Result<()> {
        Err(Errno::new(libc::ENOSYS))
    }

    pub(super) fn device(&self) -> &D {
        unreachable!("Registration cannot be constructed on this target")
    }
}
