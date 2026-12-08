use crate::{
    event,
    renderer::{post_process::blit::Blit, render_pass::color_pass, surface::Surface},
};

pub(super) struct Output(Blit);

impl Output {
    pub(super) fn new(
        device: &wgpu::Device,
        &wgpu::SurfaceConfiguration { format, .. }: &wgpu::SurfaceConfiguration,
        input_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self(
            Blit::builder()
                .device(device)
                .input_bind_group_layout(input_bind_group_layout)
                .format(format)
                .build(),
        )
    }

    pub(super) fn draw(
        &self,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
        input_bind_group: &wgpu::BindGroup,
    ) {
        self.0.draw(
            &mut color_pass(view, encoder, wgpu::LoadOp::Clear(Default::default())),
            input_bind_group,
        );
    }
}

impl event::Handler for Output {
    type Context<'a> = (&'a wgpu::Device, &'a Surface<'a>);

    fn handle(&mut self, _: &event::Event, (device, surface): Self::Context<'_>) {
        if surface.is_reformatted() {
            *self = Self::new(device, &surface.config, &self.0.get_bind_group_layout(0));
        }
    }
}
