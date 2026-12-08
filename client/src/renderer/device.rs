use base::log::warn;
use std::{
    ops::Deref,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use thiserror::Error;

pub(crate) struct Device {
    raw: wgpu::Device,
    is_lost: Arc<AtomicBool>,
}

impl Device {
    pub(crate) async fn new(adapter: &wgpu::Adapter) -> Result<(Self, wgpu::Queue), Error> {
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::IMMEDIATES
                    | wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING
                    | wgpu::Features::TEXTURE_BINDING_ARRAY
                    | wgpu::Features::TEXTURE_FORMAT_16BIT_NORM,
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await?;
        let is_lost = Arc::<AtomicBool>::default();

        device.set_device_lost_callback({
            let is_lost = is_lost.clone();
            move |reason, msg| match reason {
                wgpu::DeviceLostReason::Unknown => {
                    warn!("device lost: {msg}");
                    is_lost.store(true, Ordering::Relaxed);
                }
                wgpu::DeviceLostReason::Destroyed => {}
            }
        });

        Ok((
            Self {
                raw: device,
                is_lost,
            },
            queue,
        ))
    }

    pub(crate) fn is_lost(&self) -> bool {
        self.is_lost.load(Ordering::Relaxed)
    }
}

impl Deref for Device {
    type Target = wgpu::Device;

    fn deref(&self) -> &Self::Target {
        &self.raw
    }
}

#[derive(Debug, Error)]
pub(crate) enum Error {
    #[error("request wgpu device: {0}")]
    Request(#[from] wgpu::RequestDeviceError),
}
