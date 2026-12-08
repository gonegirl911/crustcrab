use super::{Block, sampler_binding_type, texel_copy_buffer_layout};
use crate::renderer::memory;
use bon::bon;
use bytemuck::Pod;
use std::marker::PhantomData;
use wgpu::{util::DeviceExt, wgt::TextureDataOrder};

pub(crate) struct DataTexture<B: Block> {
    raw: wgpu::Texture,
    pub(crate) mut(self) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) mut(self) bind_group: wgpu::BindGroup,
    phantom: PhantomData<[B::Repr]>,
}

#[bon]
impl<B: Block<Repr: Pod>> DataTexture<B> {
    #[builder]
    pub(crate) fn new<'a>(
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
        size: wgpu::Extent3d,
        dimension: wgpu::TextureDimension,
        #[builder(default)] state: memory::State<'a, [B::Repr]>,
        #[builder(default)] address_mode: wgpu::AddressMode,
        visibility: wgpu::ShaderStages,
        #[builder(default)] filterable: bool,
    ) -> Self {
        let mut usage = wgpu::TextureUsages::TEXTURE_BINDING;
        if !state.is_immutable() {
            usage |= wgpu::TextureUsages::COPY_DST;
        }

        let desc = wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension,
            format: B::FORMAT,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let texture = if let Some(data) = state.data() {
            device.create_texture_with_data(
                queue,
                &desc,
                TextureDataOrder::LayerMajor,
                bytemuck::cast_slice(data),
            )
        } else {
            device.create_texture(&desc)
        };

        let view = texture.create_view(&Default::default());

        let filter = if filterable {
            wgpu::FilterMode::Linear
        } else {
            wgpu::FilterMode::Nearest
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: address_mode,
            address_mode_v: address_mode,
            address_mode_w: address_mode,
            mag_filter: filter,
            min_filter: filter,
            ..Default::default()
        });

        let sample_type = B::sample_type(filterable);
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility,
                    ty: wgpu::BindingType::Texture {
                        sample_type,
                        view_dimension: match dimension {
                            wgpu::TextureDimension::D1 => wgpu::TextureViewDimension::D1,
                            wgpu::TextureDimension::D2 if size.depth_or_array_layers > 1 => {
                                wgpu::TextureViewDimension::D2Array
                            }
                            wgpu::TextureDimension::D2 => wgpu::TextureViewDimension::D2,
                            wgpu::TextureDimension::D3 => wgpu::TextureViewDimension::D3,
                        },
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility,
                    ty: wgpu::BindingType::Sampler(sampler_binding_type(sample_type)),
                    count: None,
                },
            ],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        Self {
            raw: texture,
            bind_group_layout,
            bind_group,
            phantom: PhantomData,
        }
    }

    pub(crate) fn write(&self, queue: &wgpu::Queue, data: &[B::Repr]) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.raw,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(data),
            texel_copy_buffer_layout(&self.raw),
            self.raw.size(),
        );
    }

    pub(crate) fn width(&self) -> u32 {
        self.raw.width()
    }

    pub(crate) fn height(&self) -> u32 {
        self.raw.height()
    }
}
