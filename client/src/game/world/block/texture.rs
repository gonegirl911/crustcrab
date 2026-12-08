use super::definition::TEX_PATHS;
use crate::{
    asset::IMAGES,
    renderer::texture::image::{ColorSpace, ImageTextureBindingArray},
};
use std::ops::Deref;

struct BindingArray(ImageTextureBindingArray);

impl BindingArray {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let data = TEX_PATHS
            .iter()
            .map(|path| &IMAGES[format!("blocks/{path}")])
            .collect::<Vec<_>>();
        Self(
            ImageTextureBindingArray::builder()
                .device(device)
                .queue(queue)
                .data(data)
                .color_space(ColorSpace::Srgb)
                .mip_level_count(4)
                .address_mode(wgpu::AddressMode::Repeat)
                .build(),
        )
    }
}

impl Deref for BindingArray {
    type Target = ImageTextureBindingArray;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
