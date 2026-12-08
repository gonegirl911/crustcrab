use crate::{asset::SHADERS, renderer::render_pipeline::RenderPipeline};
use bon::bon;
use std::ops::Deref;

pub(crate) struct Blit(RenderPipeline);

#[bon]
impl Blit {
    #[builder]
    pub(crate) fn new<'a>(
        device: &'a wgpu::Device,
        input_bind_group_layout: &'a wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> Self {
        Self(
            RenderPipeline::builder()
                .device(device)
                .shader_desc(SHADERS.descriptor("blit"))
                .bind_group_layouts(&[Some(input_bind_group_layout)])
                .format(format)
                .build(),
        )
    }

    pub(crate) fn draw(
        &self,
        render_pass: &mut wgpu::RenderPass,
        input_bind_group: &wgpu::BindGroup,
    ) {
        self.0.bind(render_pass, [input_bind_group]);
        render_pass.draw(0..3, 0..1);
    }
}

impl Deref for Blit {
    type Target = RenderPipeline;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
