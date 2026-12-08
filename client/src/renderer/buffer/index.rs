use super::Buffer;
use crate::renderer::memory;
use bytemuck::Pod;
use std::ops::Deref;

pub(crate) struct IndexBuffer<I>(Buffer<[I]>);

impl<I: Pod> IndexBuffer<I> {
    pub(crate) fn new(device: &wgpu::Device, state: memory::State<[I], usize>) -> Self {
        Self(Buffer::<[_]>::new(device, state, wgpu::BufferUsages::INDEX))
    }
}

impl<I> Deref for IndexBuffer<I> {
    type Target = Buffer<[I]>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub(crate) impl(self) trait Index: Pod {
    const FORMAT: wgpu::IndexFormat;
}

impl Index for u16 {
    const FORMAT: wgpu::IndexFormat = wgpu::IndexFormat::Uint16;
}

impl Index for u32 {
    const FORMAT: wgpu::IndexFormat = wgpu::IndexFormat::Uint32;
}
