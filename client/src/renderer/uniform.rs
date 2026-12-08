use super::{buffer::uniform::UniformBuffer, memory};
use bytemuck::Pod;

pub(crate) struct Uniform<T> {
    buffer: UniformBuffer<T>,
    pub(crate) mut(self) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) mut(self) bind_group: wgpu::BindGroup,
}

impl<T: Pod> Uniform<T> {
    pub(crate) fn new(
        device: &wgpu::Device,
        state: memory::State<T>,
        visibility: wgpu::ShaderStages,
    ) -> Self {
        let buffer = UniformBuffer::new(device, state);
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self {
            buffer,
            bind_group_layout,
            bind_group,
        }
    }

    pub(crate) fn set(&self, queue: &wgpu::Queue, value: &T) {
        self.buffer.set(queue, value);
    }
}
