mod mip;

use super::{Block, sampler_binding_type, texel_copy_buffer_layout};
use bon::bon;
use bytemuck::Pod;
use rustc_hash::FxHashMap;
use std::{marker::PhantomData, num::NonZero, slice};

pub(crate) struct ImageTexture {
    pub(crate) mut(self) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) mut(self) bind_group: wgpu::BindGroup,
}

#[bon]
impl ImageTexture {
    #[builder]
    pub(crate) fn new<'a, B, C, D>(
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
        data: D,
        color_space: ColorSpace,
        #[builder(default = 1)] mip_level_count: u32,
        #[builder(default)] address_mode: wgpu::AddressMode,
        #[builder(default)] filterable: bool,
    ) -> Self
    where
        B: Block<Component: Pod>,
        C: AsRef<[B::Component]>,
        D: Into<ImageTextureData<B, C>>,
    {
        let format = color_space.format(B::FORMAT);
        let texture = Self::create_texture(device, queue, data.into(), format, mip_level_count);
        ImageTextureBindingArray::generate_mips(device, queue, slice::from_ref(&texture));
        let view = Self::create_view(&texture);
        let sampler = Self::create_sampler(device, address_mode, filterable, mip_level_count);
        let bind_group_layout = ImageTextureBindingArray::create_bind_group_layout::<B>(
            device,
            None,
            mip_level_count,
            filterable,
        );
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
            bind_group_layout,
            bind_group,
        }
    }

    fn create_texture<B: Block<Component: Pod>, C: AsRef<[B::Component]>>(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        ImageTextureData {
            container,
            width,
            height,
            ..
        }: ImageTextureData<B, C>,
        format: wgpu::TextureFormat,
        mip_level_count: u32,
    ) -> wgpu::Texture {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let mut usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        if mip_level_count > 1 {
            usage |= wgpu::TextureUsages::RENDER_ATTACHMENT;
        }

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(container.as_ref()),
            texel_copy_buffer_layout(&texture),
            size,
        );

        texture
    }

    fn create_view(texture: &wgpu::Texture) -> wgpu::TextureView {
        texture.create_view(&Default::default())
    }

    fn create_sampler(
        device: &wgpu::Device,
        address_mode: wgpu::AddressMode,
        filterable: bool,
        mip_level_count: u32,
    ) -> wgpu::Sampler {
        let filter = if filterable {
            wgpu::FilterMode::Linear
        } else {
            wgpu::FilterMode::Nearest
        };
        device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: address_mode,
            address_mode_v: address_mode,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: if mip_level_count > 1 {
                wgpu::MipmapFilterMode::Linear
            } else {
                wgpu::MipmapFilterMode::Nearest
            },
            ..Default::default()
        })
    }
}

pub(crate) struct ImageTextureBindingArray {
    pub(crate) mut(self) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) mut(self) bind_group: wgpu::BindGroup,
}

#[bon]
impl ImageTextureBindingArray {
    #[builder]
    pub(crate) fn new<'a, B, C, D>(
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
        data: D,
        color_space: ColorSpace,
        #[builder(default = 1)] mip_level_count: u32,
        #[builder(default)] address_mode: wgpu::AddressMode,
        #[builder(default)] filterable: bool,
    ) -> Self
    where
        B: Block<Component: Pod> + 'a,
        C: AsRef<[B::Component]> + 'a,
        D: IntoIterator<Item: Into<ImageTextureData<B, C>>>,
    {
        let format = color_space.format(B::FORMAT);
        let textures = data
            .into_iter()
            .map(|data| {
                ImageTexture::create_texture(device, queue, data.into(), format, mip_level_count)
            })
            .collect::<Vec<_>>();
        let count = NonZero::new(textures.len() as u32).unwrap();

        Self::generate_mips(device, queue, &textures);

        let views = textures
            .into_iter()
            .map(|texture| ImageTexture::create_view(&texture))
            .collect::<Vec<_>>();
        let sampler =
            ImageTexture::create_sampler(device, address_mode, filterable, mip_level_count);
        let bind_group_layout =
            Self::create_bind_group_layout::<B>(device, Some(count), mip_level_count, filterable);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureViewArray(
                        &views.iter().collect::<Vec<_>>(),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            bind_group_layout,
            bind_group,
        }
    }

    fn generate_mips(device: &wgpu::Device, queue: &wgpu::Queue, textures: &[wgpu::Texture]) {
        let textures = textures
            .iter()
            .filter(|texture| texture.mip_level_count() > 1)
            .fold(FxHashMap::<_, Vec<_>>::default(), |mut acc, texture| {
                acc.entry(texture.format()).or_default().push(texture);
                acc
            });
        if textures.is_empty() {
            return;
        }

        let mut encoder = device.create_command_encoder(&Default::default());
        for (format, textures) in textures {
            let generator = mip::Generator::new(device, format);
            for texture in textures {
                generator.generate(device, &mut encoder, texture);
            }
        }
        queue.submit([encoder.finish()]);
    }

    fn create_bind_group_layout<B: Block>(
        device: &wgpu::Device,
        count: Option<NonZero<u32>>,
        mip_level_count: u32,
        filterable: bool,
    ) -> wgpu::BindGroupLayout {
        let filtering = filterable || mip_level_count > 1;
        let sample_type = B::sample_type(filtering);
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(sampler_binding_type(sample_type)),
                    count: None,
                },
            ],
        })
    }
}

pub(crate) struct ImageTextureData<B, C> {
    pub(crate) container: C,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) phantom: PhantomData<fn() -> B>,
}

pub(crate) enum ColorSpace {
    Linear,
    Srgb,
}

impl ColorSpace {
    fn format(&self, format: wgpu::TextureFormat) -> wgpu::TextureFormat {
        match self {
            Self::Linear => format.remove_srgb_suffix(),
            Self::Srgb => format.add_srgb_suffix(),
        }
    }
}
