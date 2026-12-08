use crate::{asset::SHADERS, renderer::render_pipeline::RenderPipeline};

pub(in crate::renderer) struct Tonemap(RenderPipeline);

impl Tonemap {
    pub(in crate::renderer) fn new(
        device: &wgpu::Device,
        input_bind_group_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> Self {
        Self(
            RenderPipeline::builder()
                .device(device)
                .shader_desc(SHADERS.descriptor("tonemap"))
                .bind_group_layouts(&[Some(input_bind_group_layout)])
                .format(format)
                .build(),
        )
    }

    pub(in crate::renderer) fn draw(
        &self,
        render_pass: &mut wgpu::RenderPass,
        input_bind_group: &wgpu::BindGroup,
    ) {
        self.0.bind(render_pass, [input_bind_group]);
        render_pass.draw(0..3, 0..1);
    }
}
