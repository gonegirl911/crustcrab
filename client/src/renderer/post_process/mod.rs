pub(crate) mod blit;
mod tonemap;

use super::{render_pass::color_pass, surface::Surface, texture::screen::ScreenTextureArray};
use crate::event::{self, Event};
use tonemap::Tonemap;

pub(crate) struct PostProcessor {
    textures: ScreenTextureArray<2>,
    tonemap: Tonemap,
}

impl PostProcessor {
    pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
    const CURRENT_INDEX: usize = 0;
    const SPARE_INDEX: usize = 1;

    pub(crate) fn new(device: &wgpu::Device, surface_config: &wgpu::SurfaceConfiguration) -> Self {
        let textures = ScreenTextureArray::new(device, surface_config, Self::FORMAT);
        let tonemap = Tonemap::new(device, &textures.bind_group_layout, Self::FORMAT);
        Self { textures, tonemap }
    }

    pub(crate) fn current_view(&self) -> &wgpu::TextureView {
        &self.textures.views[Self::CURRENT_INDEX]
    }

    pub(crate) fn spare_view(&self) -> &wgpu::TextureView {
        &self.textures.views[Self::SPARE_INDEX]
    }

    pub(crate) fn bind_group_layout(&self) -> &wgpu::BindGroupLayout {
        &self.textures.bind_group_layout
    }

    pub(crate) fn current_bind_group(&self) -> &wgpu::BindGroup {
        &self.textures.bind_groups[Self::CURRENT_INDEX]
    }

    pub(crate) fn spare_bind_group(&self) -> &wgpu::BindGroup {
        &self.textures.bind_groups[Self::SPARE_INDEX]
    }

    pub(crate) fn tonemap(&mut self, encoder: &mut wgpu::CommandEncoder) {
        Self::step(
            &mut self.textures,
            encoder,
            |render_pass, current_bind_group| {
                self.tonemap.draw(render_pass, current_bind_group);
            },
        );
    }

    fn step<D>(textures: &mut ScreenTextureArray<2>, encoder: &mut wgpu::CommandEncoder, draw: D)
    where
        D: FnOnce(&mut wgpu::RenderPass<'_>, &wgpu::BindGroup),
    {
        draw(
            &mut color_pass(
                &textures.views[Self::SPARE_INDEX],
                encoder,
                wgpu::LoadOp::Clear(Default::default()),
            ),
            &textures.bind_groups[Self::CURRENT_INDEX],
        );
        textures.swap(0, 1);
    }
}

impl event::Handler for PostProcessor {
    type Context<'a> = (&'a wgpu::Device, &'a Surface<'a>);

    fn handle(&mut self, event: &Event, (device, surface): Self::Context<'_>) {
        self.textures.handle(event, (device, surface));
    }
}
