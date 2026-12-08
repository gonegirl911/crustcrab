use super::Buffer;
use crate::renderer::memory;
use bytemuck::Pod;
use std::ops::Deref;

pub(in crate::renderer) struct UniformBuffer<T>(Buffer<T>);

impl<T: Pod> UniformBuffer<T> {
    pub fn new(device: &wgpu::Device, state: memory::State<T>) -> Self {
        Self(Buffer::<T>::new(device, state, wgpu::BufferUsages::UNIFORM))
    }
}

impl<T> Deref for UniformBuffer<T> {
    type Target = Buffer<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
