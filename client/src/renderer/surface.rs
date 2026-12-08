use crate::event::{self, Event};
use base::log::info;
use bitflags::bitflags;
use thiserror::Error;
use winit::{dpi::PhysicalSize, event::WindowEvent, window::Window};

pub(crate) struct Surface<'a> {
    raw: Option<wgpu::Surface<'a>>,
    pub(crate) mut(self) config: wgpu::SurfaceConfiguration,
    pending: Pending,
    changes: Changes,
}

impl<'a> Surface<'a> {
    pub(crate) fn create_raw(
        instance: &wgpu::Instance,
        target: impl Into<wgpu::SurfaceTarget<'a>>,
    ) -> Result<wgpu::Surface<'a>, wgpu::CreateSurfaceError> {
        instance.create_surface(target)
    }

    pub(crate) fn new(
        window: &dyn Window,
        raw: wgpu::Surface<'a>,
        adapter: &wgpu::Adapter,
    ) -> Result<Self, Error<'a>> {
        let (raw, config) = Self::get_config(window, raw, adapter)?;

        info!(
            "surface initialized; format: {:?}, present mode: {:?}",
            config.format, config.present_mode,
        );

        Ok(Self {
            raw: Some(raw),
            config,
            pending: Pending::CONFIGURE,
            changes: Default::default(),
        })
    }

    pub(crate) fn is_available(&self) -> bool {
        self.raw.is_some()
    }

    pub(crate) fn get_current_texture(&self) -> Option<wgpu::CurrentSurfaceTexture> {
        if self.pending.contains(Pending::CONFIGURE) {
            return None;
        }

        self.raw.as_ref().map(wgpu::Surface::get_current_texture)
    }

    pub(crate) fn request_configure(&mut self) {
        self.pending.insert(Pending::CONFIGURE);
    }

    pub(crate) fn is_reformatted(&self) -> bool {
        self.changes.contains(Changes::REFORMATTED)
    }

    pub(crate) fn is_resized(&self) -> bool {
        self.changes.contains(Changes::RESIZED)
    }

    pub(crate) fn recreate(
        &mut self,
        target: impl Into<wgpu::SurfaceTarget<'a>>,
        window: &dyn Window,
        instance: &wgpu::Instance,
        adapter: &wgpu::Adapter,
    ) -> Result<(), Error<'a>> {
        self.destroy();

        let raw = Self::create_raw(instance, target)?;
        let (raw, config) = Self::get_config(window, raw, adapter)?;

        if self.config.format != config.format {
            self.pending.insert(Pending::REPORT_REFORMATTED);
        }

        self.raw = Some(raw);
        self.config = config;
        self.pending.insert(Pending::CONFIGURE);
        Ok(())
    }

    pub(crate) fn destroy(&mut self) {
        self.raw = None;
    }

    fn configure(&mut self, window: &dyn Window, device: &wgpu::Device) -> bool {
        let Some(raw) = self.raw.as_ref() else {
            return false;
        };

        let PhysicalSize { width, height } = window.surface_size();
        if width == 0 || height == 0 {
            return false;
        }
        if self.config.width != width || self.config.height != height {
            self.config.width = width;
            self.config.height = height;
            self.changes |= Changes::RESIZED;
        }

        raw.configure(device, &self.config);
        true
    }

    fn get_config(
        window: &dyn Window,
        raw: wgpu::Surface<'a>,
        adapter: &wgpu::Adapter,
    ) -> Result<(wgpu::Surface<'a>, wgpu::SurfaceConfiguration), Error<'a>> {
        const SUPPORTED_FORMATS: &[wgpu::TextureFormat] = &[
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ];

        let PhysicalSize { width, height } = window.surface_size();

        let caps = raw.get_capabilities(adapter);
        if caps.formats.is_empty() {
            return Err(Error::Unsupported(raw));
        }

        let format = SUPPORTED_FORMATS
            .iter()
            .copied()
            .find(|format| caps.formats.contains(format))
            .ok_or(Error::UnsupportedFormats)?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: width.max(1),
            height: height.max(1),
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        Ok((raw, config))
    }
}

impl event::Handler for Surface<'_> {
    type Context<'a> = (&'a dyn Window, &'a wgpu::Device);

    fn handle(&mut self, event: &Event, (window, device): Self::Context<'_>) {
        self.changes = Default::default();

        match event {
            Event::Init => {
                self.pending.insert(Pending::INIT);
            }
            Event::WindowEvent(
                WindowEvent::SurfaceResized(_) | WindowEvent::ScaleFactorChanged { .. },
            ) => {
                self.pending.insert(Pending::CONFIGURE);
            }
            Event::WindowEvent(WindowEvent::RedrawRequested) => {
                if self.pending.contains(Pending::CONFIGURE) && self.configure(window, device) {
                    self.pending.remove(Pending::CONFIGURE);

                    if self.pending.contains(Pending::INIT) {
                        self.changes = Changes::all();
                        self.pending.remove(Pending::INIT);
                    }

                    if self.pending.contains(Pending::REPORT_REFORMATTED) {
                        self.pending.remove(Pending::REPORT_REFORMATTED);
                        self.changes.insert(Changes::REFORMATTED);
                    }
                }
            }
            _ => {}
        }
    }
}

bitflags! {
    struct Pending: u8 {
        const INIT = 1 << 0;
        const CONFIGURE = 1 << 1;
        const REPORT_REFORMATTED = 1 << 2;
    }

    #[derive(Default)]
    struct Changes: u8 {
        const REFORMATTED = 1 << 0;
        const RESIZED = 1 << 1;
    }
}

#[derive(Debug, Error)]
pub(crate) enum Error<'a> {
    #[error("create wgpu surface: {0}")]
    Create(#[from] wgpu::CreateSurfaceError),
    #[error("surface not supported by adapter")]
    Unsupported(wgpu::Surface<'a>),
    #[error("surface formats not supported")]
    UnsupportedFormats,
}
