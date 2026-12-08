mod block_highlight;
pub(super) mod clock;
pub(super) mod cloud;
mod fog;
pub(super) mod gui;
mod output;
pub(super) mod player;
pub(super) mod shading;
pub(super) mod sky;
mod world;

use crate::{
    event::{self, Event},
    frame,
    renderer::{
        post_process::PostProcessor, surface::Surface, texture::screen::depth::DepthTexture,
    },
};
use block_highlight::BlockHighlight;
use clock::Clock;
use crossbeam_channel::Sender;
use domain::protocol::{self, control};
use fog::Fog;
use gui::Gui;
use output::Output;
use player::Player;
use shading::Shading;
use sky::Sky;

pub(super) struct Game {
    depth_texture: DepthTexture,
    post_processor: PostProcessor,
    output: Output,
    shading: Shading,
    clock: Clock,
    player: Player,
    sky: Sky,
    clouds: cloud::Layer,
    fog: Fog,
    highlight: BlockHighlight,
    gui: Gui,
}

impl Game {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_config: &wgpu::SurfaceConfiguration,
    ) -> Self {
        let depth_texture = DepthTexture::new(device, surface_config);
        let post_processor = PostProcessor::new(device, surface_config);
        let output = Output::new(device, surface_config, post_processor.bind_group_layout());
        let shading = Shading::new(device, queue);
        let clock = Default::default();
        let player = Player::new(device);
        let sky = Sky::new(device, queue, &player.uniform.bind_group_layout);
        let clouds = cloud::Layer::new(
            device,
            queue,
            &player.uniform.bind_group_layout,
            &shading.uniform.bind_group_layout,
            post_processor.bind_group_layout(),
        );
        let fog = Fog::new(
            device,
            surface_config,
            &player.uniform.bind_group_layout,
            &sky.uniform.bind_group_layout,
            depth_texture.bind_group_layout(),
        );
        let highlight = BlockHighlight::new(
            device,
            &player.uniform.bind_group_layout,
            &shading.texture.bind_group_layout,
        );
        let gui = Gui::new(device, queue);
        Self {
            depth_texture,
            post_processor,
            output,
            shading,
            clock,
            player,
            sky,
            clouds,
            fog,
            highlight,
            gui,
        }
    }

    #[rustfmt::skip]
    pub(super) fn draw(
        &mut self,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        let time = self.clock.render_time();
        let camera = self.player.render_camera();

        self.shading.update(queue, &time);

        self.sky.draw(
            queue,
            self.post_processor.current_view(),
            encoder,
            &self.player.uniform.bind_group,
            &time,
        );

        todo!();

        self.fog.draw(
            self.post_processor.current_view(),
            encoder,
            &self.player.uniform.bind_group,
            &self.sky.uniform.bind_group,
            self.depth_texture.bind_group(),
        );

        self.highlight.draw(
            self.post_processor.current_view(),
            encoder,
            &self.player.uniform.bind_group,
            &self.shading.texture.bind_group,
            self.depth_texture.view(),
            &camera,
        );

        todo!();

        self.fog.draw(
            self.post_processor.current_view(),
            encoder,
            &self.player.uniform.bind_group,
            &self.sky.uniform.bind_group,
            self.depth_texture.bind_group(),
        );

        self.clouds.draw(
            self.fog.texture.view(),
            encoder,
            self.post_processor.spare_view(),
            &self.player.uniform.bind_group,
            &self.shading.uniform.bind_group,
            self.depth_texture.view(),
            self.post_processor.spare_bind_group(),
            &time,
            &camera,
        );

        self.fog.draw(
            self.post_processor.current_view(),
            encoder,
            &self.player.uniform.bind_group,
            &self.sky.uniform.bind_group,
            self.depth_texture.bind_group(),
        );

        self.post_processor.tonemap(encoder);

        self.gui.draw(self.post_processor.current_view(), encoder);

        self.output.draw(view, encoder, self.post_processor.current_bind_group());
    }
}

impl event::Handler for Game {
    type Context<'a> = (
        &'a Sender<protocol::player::Event>,
        &'a frame::Time,
        &'a wgpu::Device,
        &'a wgpu::Queue,
        &'a Surface<'a>,
    );

    #[rustfmt::skip]
    fn handle(
        &mut self,
        event: &Event,
        (player_tx, frame_time, device, queue, surface): Self::Context<'_>,
    ) {
        self.depth_texture.handle(event, (device, surface));
        self.post_processor.handle(event, (device, surface));
        self.output.handle(event, (device, surface));
        self.clock.handle(event, &frame_time);
        self.player.handle(event, (player_tx, &frame_time, queue, surface));
        self.fog.handle(event, (device, surface));
        self.highlight.handle(event, ());
        self.gui.handle(event, (queue, surface));

        if let Event::Control(control::Event::JoinFinished) = event {
            _ = player_tx.send(protocol::player::Event::JoinAcknowledged);
        }
    }
}
