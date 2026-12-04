use std::sync::Arc;

use anyhow::Context;
use winit::window::Window;

pub struct State {
    pub window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    configured: bool,
    motion: Motion,
}

/// Mouse-driven animation state, eased frame by frame so nothing ever jumps.
struct Motion {
    last_ms: f64,
    /// Shader clock. Runs faster while the pointer moves (see `energy`).
    time: f32,
    /// Smoothed pointer position, -1..1 with +y up.
    mouse: [f32; 2],
    /// Smoothed pointer speed: spikes when the mouse moves, decays when it stops.
    energy: f32,
}

impl Motion {
    fn new() -> Self {
        Self { last_ms: now_ms(), time: 0.0, mouse: [0.0, 0.0], energy: 0.0 }
    }

    fn update(&mut self, target: [f32; 2]) {
        let now = now_ms();
        // Clamp so a backgrounded tab doesn't cause a huge jump when it returns.
        let dt = (((now - self.last_ms) / 1000.0) as f32).clamp(0.0, 0.1);
        self.last_ms = now;
        if dt == 0.0 {
            return;
        }

        // Frame-rate independent exponential easing towards `target`.
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();

        let prev = self.mouse;
        let k = ease(MOUSE_FOLLOW);
        self.mouse[0] += (target[0] - self.mouse[0]) * k;
        self.mouse[1] += (target[1] - self.mouse[1]) * k;

        let speed = ((self.mouse[0] - prev[0]).hypot(self.mouse[1] - prev[1]) / dt).min(MAX_SPEED);
        // Rise quickly when moving, fall back slowly when still.
        let rate = if speed > self.energy { ENERGY_RISE } else { ENERGY_DECAY };
        self.energy += (speed - self.energy) * ease(rate);

        self.time += dt * (1.0 + SPIN_UP * self.energy);
    }
}

// Motion tuning.
/// How quickly the smoothed pointer follows the real one (1/s). Lower = lazier.
const MOUSE_FOLLOW: f32 = 4.0;
/// Pointer speed cap, in viewport-halves per second.
const MAX_SPEED: f32 = 4.0;
const ENERGY_RISE: f32 = 6.0;
const ENERGY_DECAY: f32 = 1.2;
/// How much extra swirl speed one unit of energy adds (1.0 = double speed).
const SPIN_UP: f32 = 1.5;

/// Fraction of the canvas' physical pixel size to render at. The browser then
/// upscales the result to the CSS size, giving coarser detail and less GPU work.
const RENDER_SCALE: f64 = 0.5;

/// Matches `struct Uniforms` in shader.wgsl: (vec3 + f32) + vec4 = 8 floats.
const UNIFORM_SIZE: u64 = 32;

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

impl State {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        // Uses WebGPU when the browser supports it, otherwise falls back to WebGL2.
        let instance = wgpu::util::new_instance_with_webgpu_detection(
            wgpu::InstanceDescriptor::new_without_display_handle(),
        )
        .await;

        let surface = instance.create_surface(window.clone())?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .context("no suitable GPU adapter")?;
        log::info!("using adapter: {:?}", adapter.get_info());

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("device"),
                // WebGL2-safe limits, raised to whatever the adapter actually supports.
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await?;

        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .context("surface is not supported by the adapter")?;
        // Shadertoy writes colours straight to the screen without sRGB encoding,
        // so prefer a non-sRGB format to get the same look.
        let caps = surface.get_capabilities(&adapter);
        if let Some(linear) = caps.formats.iter().copied().find(|f| !f.is_srgb()) {
            config.format = linear;
        }

        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("accretion"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(config.format.into())],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniforms"),
            size: UNIFORM_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uniforms"),
            // Layout is derived automatically from the shader (`layout: None` above).
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            pipeline,
            uniform_buffer,
            bind_group,
            configured: false,
            motion: Motion::new(),
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        let max = self.device.limits().max_texture_dimension_2d;
        let scale = |v: u32| ((v as f64 * RENDER_SCALE).round() as u32).clamp(1, max);
        let (width, height) = (scale(width), scale(height));
        // Reconfiguring clears the canvas, so skip it when nothing actually changed.
        if self.configured && width == self.config.width && height == self.config.height {
            return;
        }
        // wgpu also resizes the canvas backing store to this size on `configure`.
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.configured = true;
    }

    /// `pointer` is the raw pointer position, -1..1 with +y up.
    pub fn render(&mut self, pointer: [f32; 2]) {
        self.motion.update(pointer);
        if !self.configured {
            return;
        }

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            other => {
                log::warn!("skipping frame: {other:?}");
                return;
            }
        };

        // iResolution = (width, height, pixel aspect ratio), iTime = shader clock,
        // iMouse = (smoothed x, smoothed y, energy, unused).
        let m = &self.motion;
        let uniforms = [
            self.config.width as f32,
            self.config.height as f32,
            1.0,
            m.time,
            m.mouse[0],
            m.mouse[1],
            m.energy,
            0.0,
        ];
        let bytes: Vec<u8> = uniforms.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.queue.write_buffer(&self.uniform_buffer, 0, &bytes);

        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.05, g: 0.06, b: 0.09, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            // Fullscreen triangle.
            pass.draw(0..3, 0..1);
        }

        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}
