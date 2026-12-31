//! The PC side of the probe's triangle (ps4/gpu/README.md): the console's saved frame drawn
//! offscreen with the same shader, size and formats (B8G8R8A8 UNORM drawn through its sRGB view,
//! as the console's swapchain is), for the comparison.
//!   probe-host OUT.ppm [--software]
use gm_ps4_gpu_probe::triangle::{Readback, Scene, describe, device};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "triangle-pc.ppm".into());
    let software = args.any(|a| a == "--software");
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: software,
        compatible_surface: None,
        ..Default::default()
    }))
    .expect("no adapter");
    describe(&adapter);
    let (device, queue) = device(&adapter).expect("no device");
    let (w, h) = (1920, 1080);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("triangle"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[wgpu::TextureFormat::Bgra8UnormSrgb],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        format: Some(wgpu::TextureFormat::Bgra8UnormSrgb),
        ..Default::default()
    });
    let scene = Scene::new(&device, wgpu::TextureFormat::Bgra8UnormSrgb);
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    scene.draw(&queue, &mut encoder, &view, 0.0, w as f32 / h as f32);
    let readback = Readback::copy(&device, &mut encoder, &texture);
    queue.submit([encoder.finish()]);
    match readback.save(&device, true, &out) {
        Ok(s) => println!("probe-host: {out}: {s}"),
        Err(e) => {
            eprintln!("probe-host: {e}");
            std::process::exit(1);
        }
    }
}
