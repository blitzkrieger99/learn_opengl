use lo_window::LoWindow;
use pollster::block_on;
use wgpu::{
    Color, CurrentSurfaceTexture, Device, DeviceDescriptor, Instance, InstanceDescriptor, LoadOp,
    Operations, PowerPreference, PresentMode, Queue, RenderPassColorAttachment,
    RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface, SurfaceColorSpace,
    SurfaceConfiguration, TextureUsages,
};

pub struct Renderer {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    needs_reconfigure: bool,
}

impl Renderer {
    pub fn new(window: &LoWindow) -> Self {
        block_on(Self::init(window))
    }

    async fn init(window: &LoWindow) -> Self {
        let display = window.raw().clone();

        let instance = Instance::new(InstanceDescriptor::new_with_display_handle(Box::new(
            display,
        )));
        let surface = instance.create_surface(window.raw().clone()).unwrap();
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .unwrap();
        //        let (device, queue) = adapter.request_device(&Default::default()).await.unwrap();

        let info = adapter.get_info();
        eprintln!("wgpu adapter: {} (backend {:?})", info.name, info.backend);
        let mut device_desc = DeviceDescriptor::default();
        device_desc.required_limits = adapter.limits();
        let (device, queue) = adapter.request_device(&device_desc).await.unwrap();

        let caps = surface.get_capabilities(&adapter);
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: caps.formats[0],
            width: window.size().0.max(1),
            height: window.size().1.max(1),
            present_mode: PresentMode::Fifo, // vsync
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            color_space: SurfaceColorSpace::Auto,
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        Self {
            surface,
            device,
            queue,
            config,
            needs_reconfigure: false,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn clear(&mut self, r: f64, g: f64, b: f64) {
        if self.needs_reconfigure {
            self.needs_reconfigure = false;
            self.surface.configure(&self.device, &self.config);
        }

        let frame = loop {
            match self.surface.get_current_texture() {
                CurrentSurfaceTexture::Success(frame) => break frame,
                CurrentSurfaceTexture::Suboptimal(frame) => {
                    self.needs_reconfigure = true;
                    break frame;
                }
                CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                    self.surface.configure(&self.device, &self.config);
                }
                _ => return,
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let _pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("clear_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None, // 2D-target, depth_slice doesn't need.
                    ops: Operations {
                        load: LoadOp::Clear(Color { r, g, b, a: 1.0 }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}
