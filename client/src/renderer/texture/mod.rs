pub(crate) mod data;
pub(crate) mod image;
pub(crate) mod screen;

use base::color::Rgba;

pub(crate) trait Block {
    type Component;
    type Repr;

    const FORMAT: wgpu::TextureFormat;

    fn sample_type(filterable: bool) -> wgpu::TextureSampleType {
        match Self::FORMAT.sample_type(None, None) {
            Some(wgpu::TextureSampleType::Float { .. }) => {
                wgpu::TextureSampleType::Float { filterable }
            }
            Some(sample_type) => sample_type,
            None => {
                unreachable!();
            }
        }
    }
}

macro_rules! define_formats {
    ($($format:ident => $component:ty, $repr:ty);* $(;)?) => {
        $(
            pub(crate) struct $format;

            impl Block for $format {
                type Component = $component;
                type Repr = $repr;

                const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::$format;
            }
        )*
    };
}

define_formats! {
    R8Unorm => u8, u8;
    Rgba16Unorm => u16, Rgba<u16>;
}

fn texel_copy_buffer_layout(texture: &wgpu::Texture) -> wgpu::TexelCopyBufferLayout {
    let format = texture.format();
    let size = texture.size();
    let (block_width, block_height) = format.block_dimensions();
    let block_copy_size = format.block_copy_size(None).unwrap();
    wgpu::TexelCopyBufferLayout {
        bytes_per_row: Some(size.width / block_width * block_copy_size),
        rows_per_image: Some(size.height / block_height),
        ..Default::default()
    }
}

fn sampler_binding_type(sample_type: wgpu::TextureSampleType) -> wgpu::SamplerBindingType {
    if matches!(
        sample_type,
        wgpu::TextureSampleType::Float { filterable: true }
    ) {
        wgpu::SamplerBindingType::Filtering
    } else {
        wgpu::SamplerBindingType::NonFiltering
    }
}
