pub(crate) mod index;
pub(super) mod uniform;
pub(crate) mod vertex;

use super::memory;
use bytemuck::Pod;
use std::{marker::PhantomData, ops::Deref};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

pub(crate) struct Buffer<T: ?Sized> {
    raw: wgpu::Buffer,
    phantom: PhantomData<T>,
}

impl<T: Pod> Buffer<T> {
    pub(super) fn new(
        device: &wgpu::Device,
        state: memory::State<T>,
        usage: wgpu::BufferUsages,
    ) -> Self {
        Self {
            raw: Buffer::<[_]>::new(device, memory::State::from_ref(state), usage).raw,
            phantom: PhantomData,
        }
    }

    pub(super) fn set(&self, queue: &wgpu::Queue, value: &T) {
        queue.write_buffer(&self.raw, 0, bytemuck::bytes_of(value));
    }
}

impl<T> Buffer<[T]> {
    pub(crate) fn len(&self) -> u32 {
        (self.raw.size() / size_of::<T>() as u64) as u32
    }
}

impl<T: Pod> Buffer<[T]> {
    fn new(
        device: &wgpu::Device,
        state: memory::State<[T], usize>,
        usage: wgpu::BufferUsages,
    ) -> Self {
        Self::try_new(device, state, usage).unwrap()
    }

    fn try_new(
        device: &wgpu::Device,
        state: memory::State<[T], usize>,
        mut usage: wgpu::BufferUsages,
    ) -> Option<Self> {
        const { assert!(size_of::<T>() != 0) };

        let len = state.len();
        if len == 0 {
            return None;
        }

        let size = len * size_of::<T>();
        if !size.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT as usize) {
            panic!(
                "buffer size must be a multiple of {} bytes",
                wgpu::COPY_BUFFER_ALIGNMENT,
            );
        }

        if !state.is_immutable() {
            usage |= wgpu::BufferUsages::COPY_DST;
        }

        let buffer = if let Some(data) = state.data() {
            device.create_buffer_init(&BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(data),
                usage,
            })
        } else {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size as u64,
                usage,
                mapped_at_creation: false,
            })
        };
        Some(Self {
            raw: buffer,
            phantom: PhantomData,
        })
    }
}

impl<T: ?Sized> Deref for Buffer<T> {
    type Target = wgpu::Buffer;

    fn deref(&self) -> &Self::Target {
        &self.raw
    }
}
