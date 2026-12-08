use base::log::info;

pub(crate) async fn request(
    instance: &wgpu::Instance,
    surface: &wgpu::Surface<'_>,
) -> Result<wgpu::Adapter, wgpu::RequestAdapterError> {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(surface),
            ..Default::default()
        })
        .await?;

    let wgpu::AdapterInfo { name, backend, .. } = adapter.get_info();
    info!("adapter initialized; name: {name}, backend: {backend:?}");

    Ok(adapter)
}
