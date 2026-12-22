//! wgpu glass/material renderer for the AURA shell host (M2).
//!
//! The renderer draws directly into a Win32 HWND:
//! - a procedural wallpaper (two soft glows, subtle wave pattern, vignette),
//! - one Frosted Glass panel with backdrop blur, border highlight and shadow,
//! - one Soft Acrylic dock surface,
//! - a reveal animation (slide + fade) driven by the animation engine.
//!
//! Blur, shadow and tint come from the selected material and the active
//! performance profile. The layer set is fixed sample content in M2; M3 puts
//! real widgets on top of the same renderer.

use std::collections::HashMap;
use std::fmt;
use std::num::NonZeroIsize;

use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, Win32WindowHandle, WindowsDisplayHandle,
};
use wgpu::{
    AddressMode, BindGroup, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry,
    BindingResource, BindingType, BlendState, Buffer, BufferBinding, BufferBindingType,
    BufferDescriptor, BufferUsages, Color, ColorTargetState, ColorWrites,
    CommandEncoderDescriptor, CurrentSurfaceTexture, Device, DeviceDescriptor, Extent3d,
    FilterMode, FragmentState, Instance, InstanceDescriptor, LoadOp, MultisampleState,
    Operations, Origin3d, PipelineLayoutDescriptor, PowerPreference, PresentMode, PrimitiveState,
    Queue, RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, RequestAdapterOptions, SamplerBindingType, SamplerDescriptor,
    ShaderModuleDescriptor, ShaderSource, ShaderStages, StoreOp, Surface, SurfaceConfiguration,
    SurfaceTargetUnsafe, TexelCopyBufferLayout, TexelCopyTextureInfo, Texture, TextureAspect,
    TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
    TextureViewDescriptor, TextureViewDimension, VertexAttribute, VertexBufferLayout,
    VertexFormat, VertexState, VertexStepMode,
};

use crate::profile::PerformanceProfile;
use crate::text::{FontFace, ATLAS_SIZE};
use crate::theme::{MaterialKind, Rgba, Theme, ThemeMode};
use crate::ui::{Frame, TextAlign};

const SHADER: &str = include_str!("glass.wgsl");
const UI_SHADER: &str = include_str!("ui.wgsl");
/// 8 vec4<f32> = 32 floats = 128 bytes.
const UNIFORM_FLOATS: usize = 32;
const SHAPE_STRIDE: u64 = 44;
const TEXT_STRIDE: u64 = 32;

/// Per-frame scene inputs.
pub struct SceneState<'a> {
    pub theme: &'a Theme,
    pub profile: PerformanceProfile,
    /// Seconds since the scene started (moves the subtle wallpaper wave).
    pub time: f32,
    /// Reveal progress: 0 = hidden, 1 = fully shown.
    pub reveal: f32,
    /// Reduced-transparency accessibility setting: no blur, opaque glass.
    pub reduced_transparency: bool,
    /// DPI scale (physical pixels per logical pixel), for example 2.0 on the Surface Pro 6.
    pub scale: f32,
    /// UI overlay for this frame (Home screen, dock, app drawer). None = glass only.
    pub frame: Option<&'a Frame>,
}

#[derive(Debug, Clone)]
pub struct RendererInfo {
    pub adapter_name: String,
    pub backend: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub vsync: bool,
}

impl fmt::Display for RendererInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "adapter={} backend={} format={} size={}x{} vsync={}",
            self.adapter_name, self.backend, self.format, self.width, self.height, self.vsync
        )
    }
}

#[derive(Debug)]
pub enum RenderError {
    Surface(String),
    Adapter(String),
    Device(String),
    Config(String),
    Lost,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Surface(message) => write!(f, "surface error: {message}"),
            RenderError::Adapter(message) => write!(f, "no usable GPU adapter: {message}"),
            RenderError::Device(message) => write!(f, "GPU device error: {message}"),
            RenderError::Config(message) => write!(f, "GPU config error: {message}"),
            RenderError::Lost => write!(f, "surface lost"),
        }
    }
}

impl std::error::Error for RenderError {}

pub struct Renderer {
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    device: Device,
    queue: Queue,
    pipeline: RenderPipeline,
    uniform: Buffer,
    bind_group: BindGroup,
    info: RendererInfo,
    width: u32,
    height: u32,
    srgb_target: bool,
    // M3 UI overlay resources (rounded shapes + glyph atlas text).
    ui_uniform: Buffer,
    ui_bind_group: BindGroup,
    atlas_texture: Texture,
    atlas_bind_group: BindGroup,
    shape_pipeline: RenderPipeline,
    text_pipeline: RenderPipeline,
    shape_buffer: Option<Buffer>,
    shape_capacity: u64,
    text_buffer: Option<Buffer>,
    text_capacity: u64,
    font: Option<FontFace>,
    glyph_map: HashMap<(char, u32), GlyphSlot>,
    atlas_pen_x: u32,
    atlas_pen_y: u32,
    atlas_row_h: u32,
}

#[derive(Clone, Copy)]
struct GlyphSlot {
    x0: i32,
    y0: i32,
    w: u32,
    h: u32,
    advance: f32,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
}

const SHAPE_ATTRS: [VertexAttribute; 5] = [
    VertexAttribute { format: VertexFormat::Float32x2, offset: 0, shader_location: 0 },
    VertexAttribute { format: VertexFormat::Float32x2, offset: 8, shader_location: 1 },
    VertexAttribute { format: VertexFormat::Float32x2, offset: 16, shader_location: 2 },
    VertexAttribute { format: VertexFormat::Float32, offset: 24, shader_location: 3 },
    VertexAttribute { format: VertexFormat::Float32x4, offset: 28, shader_location: 4 },
];

const TEXT_ATTRS: [VertexAttribute; 3] = [
    VertexAttribute { format: VertexFormat::Float32x2, offset: 0, shader_location: 0 },
    VertexAttribute { format: VertexFormat::Float32x2, offset: 8, shader_location: 1 },
    VertexAttribute { format: VertexFormat::Float32x4, offset: 16, shader_location: 2 },
];

#[derive(Default)]
struct ByteWriter {
    bytes: Vec<u8>,
}

impl ByteWriter {
    fn f(&mut self, value: f32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }
}

impl Renderer {
    /// Create a renderer for the window `hwnd`. `vsync = false` turns off
    /// presentation pacing for benchmarks.
    pub fn new(hwnd: isize, width: u32, height: u32, vsync: bool) -> Result<Self, RenderError> {
        if width == 0 || height == 0 {
            return Err(RenderError::Config("window size is zero".into()));
        }
        let hwnd = NonZeroIsize::new(hwnd)
            .ok_or_else(|| RenderError::Surface("null window handle".into()))?;

        // Windows-only shell: use the DX12 backend directly and skip Vulkan probing.
        let mut instance_desc = InstanceDescriptor::new_without_display_handle();
        instance_desc.backends = wgpu::Backends::DX12;
        let instance = Instance::new(instance_desc);
        // SAFETY: the HWND outlives this renderer. The caller drops the renderer
        // before the window is destroyed.
        let surface: Surface<'static> = unsafe {
            instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(RawDisplayHandle::Windows(WindowsDisplayHandle::new())),
                raw_window_handle: RawWindowHandle::Win32(Win32WindowHandle::new(hwnd)),
            })
        }
        .map_err(|err| RenderError::Surface(err.to_string()))?;

        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::LowPower,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(|err| RenderError::Adapter(err.to_string()))?;

        let adapter_info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            label: Some("AURA ui device"),
            ..Default::default()
        }))
        .map_err(|err| RenderError::Device(err.to_string()))?;

        let mut config = surface
            .get_default_config(&adapter, width, height)
            .ok_or_else(|| RenderError::Config("surface is not supported by the adapter".into()))?;
        config.width = width;
        config.height = height;
        config.present_mode = if vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        surface.configure(&device, &config);

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("AURA uniform layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("AURA pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("AURA glass shader"),
            source: ShaderSource::Wgsl(std::borrow::Cow::Borrowed(SHADER)),
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("AURA glass pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let uniform = device.create_buffer(&BufferDescriptor {
            label: Some("AURA scene uniforms"),
            size: (UNIFORM_FLOATS * 4) as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("AURA scene bind group"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: BindingResource::Buffer(BufferBinding {
                    buffer: &uniform,
                    offset: 0,
                    size: None,
                }),
            }],
        });

        // ---- M3 UI overlay resources (rounded shapes + text atlas) ----
        let ui_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("AURA ui layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let ui_uniform = device.create_buffer(&BufferDescriptor {
            label: Some("AURA ui screen"),
            size: 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ui_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("AURA ui screen group"),
            layout: &ui_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: BindingResource::Buffer(BufferBinding {
                    buffer: &ui_uniform,
                    offset: 0,
                    size: None,
                }),
            }],
        });
        let atlas_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("AURA atlas layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let atlas_texture = device.create_texture(&TextureDescriptor {
            label: Some("AURA glyph atlas"),
            size: Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let atlas_view = atlas_texture.create_view(&TextureViewDescriptor::default());
        let atlas_sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("AURA atlas sampler"),
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let atlas_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("AURA atlas group"),
            layout: &atlas_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&atlas_view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&atlas_sampler),
                },
            ],
        });
        let ui_shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("AURA ui shader"),
            source: ShaderSource::Wgsl(std::borrow::Cow::Borrowed(UI_SHADER)),
        });
        let shape_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("AURA shape layout"),
            bind_group_layouts: &[Some(&ui_layout)],
            immediate_size: 0,
        });
        let shape_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("AURA shape pipeline"),
            layout: Some(&shape_layout),
            vertex: VertexState {
                module: &ui_shader,
                entry_point: Some("vs_shape"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: SHAPE_STRIDE,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &SHAPE_ATTRS,
                })],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &ui_shader,
                entry_point: Some("fs_shape"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let text_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("AURA text layout"),
            bind_group_layouts: &[Some(&ui_layout), Some(&atlas_layout)],
            immediate_size: 0,
        });
        let text_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("AURA text pipeline"),
            layout: Some(&text_layout),
            vertex: VertexState {
                module: &ui_shader,
                entry_point: Some("vs_text"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: TEXT_STRIDE,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &TEXT_ATTRS,
                })],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &ui_shader,
                entry_point: Some("fs_text"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let font = FontFace::load_system();

        let srgb_target = matches!(
            config.format,
            TextureFormat::Bgra8UnormSrgb | TextureFormat::Rgba8UnormSrgb
        );
        let info = RendererInfo {
            adapter_name: adapter_info.name,
            backend: format!("{:?}", adapter_info.backend),
            format: format!("{:?}", config.format),
            width,
            height,
            vsync,
        };

        Ok(Self {
            surface,
            config,
            device,
            queue,
            pipeline,
            uniform,
            bind_group,
            info,
            width,
            height,
            srgb_target,
            ui_uniform,
            ui_bind_group,
            atlas_texture,
            atlas_bind_group,
            shape_pipeline,
            text_pipeline,
            shape_buffer: None,
            shape_capacity: 0,
            text_buffer: None,
            text_capacity: 0,
            font,
            glyph_map: HashMap::new(),
            atlas_pen_x: 0,
            atlas_pen_y: 0,
            atlas_row_h: 0,
        })
    }

    pub fn info(&self) -> &RendererInfo {
        &self.info
    }

    /// Reconfigure the swap chain to a new pixel size.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 || (width == self.width && height == self.height) {
            return;
        }
        self.width = width;
        self.height = height;
        self.config.width = width;
        self.config.height = height;
        self.info.width = width;
        self.info.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    /// Render one frame and present it. Returns `Ok(false)` when the frame was
    /// skipped (occluded, timed out, or the surface was reconfigured).
    pub fn render(&mut self, scene: &SceneState) -> Result<bool, RenderError> {
        let uniform = build_uniform(scene, self.width as f32, self.height as f32, self.srgb_target);
        let mut bytes = [0u8; UNIFORM_FLOATS * 4];
        for (index, value) in uniform.iter().enumerate() {
            bytes[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        self.queue.write_buffer(&self.uniform, 0, &bytes);

        // UI overlay vertex data (rounded shapes + text glyphs).
        let mut shape_bytes = ByteWriter::default();
        let mut text_bytes = ByteWriter::default();
        if let Some(frame) = scene.frame {
            build_shape_vertices(frame, scene.scale, self.srgb_target, &mut shape_bytes);
            self.build_text_vertices(frame, scene.scale, self.srgb_target, &mut text_bytes);
        }
        let shape_count = (shape_bytes.bytes.len() as u64 / SHAPE_STRIDE) as u32;
        let text_count = (text_bytes.bytes.len() as u64 / TEXT_STRIDE) as u32;
        let screen = [self.width as f32, self.height as f32, 0.0f32, 0.0f32];
        let mut screen_bytes = [0u8; 16];
        for (i, value) in screen.iter().enumerate() {
            screen_bytes[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        self.queue.write_buffer(&self.ui_uniform, 0, &screen_bytes);
        if shape_count > 0 {
            Self::upload_vertices(
                &self.device,
                &self.queue,
                &mut self.shape_buffer,
                &mut self.shape_capacity,
                &shape_bytes.bytes,
            );
        }
        if text_count > 0 {
            Self::upload_vertices(
                &self.device,
                &self.queue,
                &mut self.text_buffer,
                &mut self.text_capacity,
                &text_bytes.bytes,
            );
        }

        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(texture) | CurrentSurfaceTexture::Suboptimal(texture) => {
                texture
            }
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(false);
            }
            CurrentSurfaceTexture::Lost => return Err(RenderError::Lost),
            _ => return Ok(false),
        };

        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("AURA frame"),
        });
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("AURA glass pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);

            if shape_count > 0 {
                if let Some(buffer) = self.shape_buffer.as_ref() {
                    pass.set_pipeline(&self.shape_pipeline);
                    pass.set_bind_group(0, &self.ui_bind_group, &[]);
                    pass.set_vertex_buffer(0, buffer.slice(..));
                    pass.draw(0..shape_count, 0..1);
                }
            }
            if text_count > 0 {
                if let Some(buffer) = self.text_buffer.as_ref() {
                    pass.set_pipeline(&self.text_pipeline);
                    pass.set_bind_group(0, &self.ui_bind_group, &[]);
                    pass.set_bind_group(1, &self.atlas_bind_group, &[]);
                    pass.set_vertex_buffer(0, buffer.slice(..));
                    pass.draw(0..text_count, 0..1);
                }
            }
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        Ok(true)
    }
}

impl Renderer {
    fn upload_vertices(
        device: &Device,
        queue: &Queue,
        buffer: &mut Option<Buffer>,
        capacity: &mut u64,
        bytes: &[u8],
    ) {
        if bytes.is_empty() {
            return;
        }
        let needed = bytes.len() as u64;
        if buffer.is_none() || *capacity < needed {
            let cap = needed.next_power_of_two().max(4096);
            *buffer = Some(device.create_buffer(&BufferDescriptor {
                label: Some("AURA ui vertices"),
                size: cap,
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            *capacity = cap;
        }
        if let Some(buf) = buffer.as_ref() {
            queue.write_buffer(buf, 0, bytes);
        }
    }

    fn build_text_vertices(&mut self, frame: &Frame, scale: f32, srgb: bool, w: &mut ByteWriter) {
        for item in &frame.texts {
            if item.text.is_empty() {
                continue;
            }
            let px_size = (item.size * scale).round().max(8.0);
            let (ascent, width) = {
                let Some(font) = self.font.as_ref() else {
                    return;
                };
                (font.ascent(px_size), font.measure(&item.text, px_size))
            };
            let mut pen_x = match item.align {
                TextAlign::Left => item.x * scale,
                TextAlign::Center => item.x * scale - width * 0.5,
            };
            let baseline = item.y * scale + ascent;
            let color = color_for_target(item.color, srgb);
            let alpha = item.color.a as f32 / 255.0;
            let chars: Vec<char> = item.text.chars().collect();
            for ch in chars {
                let Some(slot) = self.glyph(ch, px_size as u32) else {
                    break;
                };
                if slot.w > 0 && slot.h > 0 {
                    let gx0 = pen_x + slot.x0 as f32;
                    let gy0 = baseline - slot.y0 as f32 - slot.h as f32;
                    let gx1 = gx0 + slot.w as f32;
                    let gy1 = gy0 + slot.h as f32;
                    push_text_quad(w, gx0, gy0, gx1, gy1, slot.u0, slot.v0, slot.u1, slot.v1, color, alpha);
                }
                pen_x += slot.advance;
            }
        }
    }

    fn glyph(&mut self, ch: char, px: u32) -> Option<GlyphSlot> {
        if let Some(slot) = self.glyph_map.get(&(ch, px)) {
            return Some(*slot);
        }
        let raster = {
            let font = self.font.as_ref()?;
            font.rasterize(ch, px as f32)
        };
        let advance = raster.advance;
        if raster.width == 0 || raster.height == 0 {
            let slot = GlyphSlot {
                x0: raster.xmin,
                y0: raster.ymin,
                w: 0,
                h: 0,
                advance,
                u0: 0.0,
                v0: 0.0,
                u1: 0.0,
                v1: 0.0,
            };
            self.glyph_map.insert((ch, px), slot);
            return Some(slot);
        }
        let w = raster.width;
        let h = raster.height;
        if self.atlas_pen_x + w + 1 > ATLAS_SIZE {
            self.atlas_pen_x = 0;
            self.atlas_pen_y += self.atlas_row_h + 1;
            self.atlas_row_h = 0;
        }
        if self.atlas_pen_y + h + 1 > ATLAS_SIZE {
            // Atlas is full: start again from an empty map. Reset the UV slots.
            self.glyph_map.clear();
            self.atlas_pen_x = 0;
            self.atlas_pen_y = 0;
            self.atlas_row_h = 0;
        }
        let ax = self.atlas_pen_x;
        let ay = self.atlas_pen_y;
        self.queue.write_texture(
            TexelCopyTextureInfo {
                texture: &self.atlas_texture,
                mip_level: 0,
                origin: Origin3d { x: ax, y: ay, z: 0 },
                aspect: TextureAspect::All,
            },
            &raster.coverage,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w),
                rows_per_image: Some(h),
            },
            Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.atlas_pen_x += w + 1;
        self.atlas_row_h = self.atlas_row_h.max(h);
        let size = ATLAS_SIZE as f32;
        let slot = GlyphSlot {
            x0: raster.xmin,
            y0: raster.ymin,
            w,
            h,
            advance,
            u0: ax as f32 / size,
            v0: ay as f32 / size,
            u1: (ax + w) as f32 / size,
            v1: (ay + h) as f32 / size,
        };
        self.glyph_map.insert((ch, px), slot);
        Some(slot)
    }
}

fn build_shape_vertices(frame: &Frame, scale: f32, srgb: bool, w: &mut ByteWriter) {
    for shape in &frame.shapes {
        let x0 = shape.x * scale;
        let y0 = shape.y * scale;
        let sw = (shape.w * scale).max(0.0);
        let sh = (shape.h * scale).max(0.0);
        let x1 = x0 + sw;
        let y1 = y0 + sh;
        let radius = (shape.radius * scale).min(sw * 0.5).min(sh * 0.5).max(0.0);
        let c = color_for_target(shape.color, srgb);
        let a = shape.color.a as f32 / 255.0;
        let corners = [
            (x0, y0, 0.0f32, 0.0f32),
            (x1, y0, 1.0, 0.0),
            (x0, y1, 0.0, 1.0),
            (x0, y1, 0.0, 1.0),
            (x1, y0, 1.0, 0.0),
            (x1, y1, 1.0, 1.0),
        ];
        for (px, py, lu, lv) in corners {
            w.f(px);
            w.f(py);
            w.f(lu);
            w.f(lv);
            w.f(sw);
            w.f(sh);
            w.f(radius);
            w.f(c[0]);
            w.f(c[1]);
            w.f(c[2]);
            w.f(a);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_text_quad(
    w: &mut ByteWriter,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    color: [f32; 3],
    alpha: f32,
) {
    let verts = [
        (x0, y0, u0, v0),
        (x1, y0, u1, v0),
        (x0, y1, u0, v1),
        (x0, y1, u0, v1),
        (x1, y0, u1, v0),
        (x1, y1, u1, v1),
    ];
    for (px, py, u, v) in verts {
        w.f(px);
        w.f(py);
        w.f(u);
        w.f(v);
        w.f(color[0]);
        w.f(color[1]);
        w.f(color[2]);
        w.f(alpha);
    }
}

fn channel_for_target(value: u8, srgb_target: bool) -> f32 {
    let s = value as f32 / 255.0;
    if srgb_target {
        // The swap chain format applies linear -> sRGB. Convert the theme byte.
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    } else {
        // Non-sRGB target: write sRGB values directly.
        s
    }
}

fn color_for_target(color: Rgba, srgb_target: bool) -> [f32; 3] {
    [
        channel_for_target(color.r, srgb_target),
        channel_for_target(color.g, srgb_target),
        channel_for_target(color.b, srgb_target),
    ]
}

/// Pack the scene into the uniform layout of `glass.wgsl`.
fn build_uniform(scene: &SceneState, width: f32, height: f32, srgb: bool) -> [f32; UNIFORM_FLOATS] {
    let theme = scene.theme;
    let budget = scene.profile.budget();
    let scale = scene.scale.max(0.5);
    let frost = theme.material(MaterialKind::FrostedGlass);
    let dock_material = theme.material(MaterialKind::SoftAcrylic);

    // Layer sizes in logical pixels.
    let panel_w = 560.0 * scale;
    let panel_h = 320.0 * scale;
    let dock_w = 440.0 * scale;
    let dock_h = 72.0 * scale;

    let mut u = [0.0f32; UNIFORM_FLOATS];
    // resolution: xy = size px, z = time s, w = dpi scale
    u[0] = width;
    u[1] = height;
    u[2] = scene.time;
    u[3] = scale;

    // base wallpaper color
    let base = color_for_target(theme.wallpaper_base, srgb);
    u[4..7].copy_from_slice(&base);

    // accent color
    let accent = color_for_target(theme.wallpaper_accent, srgb);
    u[8..11].copy_from_slice(&accent);

    // glass tint + strength (reduced transparency -> opaque, no blur)
    let tint = color_for_target(frost.tint, srgb);
    let mut tint_strength = frost.tint_strength;
    let mut blur_radius = frost.blur_radius;
    let mut taps = budget.blur_taps as f32;
    if scene.reduced_transparency {
        tint_strength = 1.0;
        blur_radius = 0.0;
        taps = 1.0;
    }
    u[12..15].copy_from_slice(&tint);
    u[15] = tint_strength;

    // Reserved: the M2 sample glass panel is no longer drawn (Home content is
    // the UI overlay). Values stay for uniform layout stability.
    u[16] = 0.5;
    u[17] = 0.44;
    u[18] = (panel_w * 0.5) / height;
    u[19] = (panel_h * 0.5) / height;

    // dock: center near the bottom, half size in y units
    u[20] = 0.5;
    u[21] = 1.0 - (72.0 * scale) / height;
    u[22] = (dock_w * 0.5) / height;
    u[23] = (dock_h * 0.5) / height;

    // fx: blur radius (y units), shadow strength, border strength, reveal
    let shadow = if budget.dynamic_shadows {
        frost.shadow_strength * budget.shadow_scale
    } else {
        0.0
    };
    u[24] = (blur_radius * scale) / height;
    u[25] = shadow;
    u[26] = frost.border_strength;
    u[27] = scene.reveal.clamp(0.0, 1.0);

    // misc: dark flag, reduced transparency flag, blur taps, dock tint strength
    u[28] = if matches!(theme.mode, ThemeMode::Dark) {
        1.0
    } else {
        0.0
    };
    u[29] = if scene.reduced_transparency { 1.0 } else { 0.0 };
    u[30] = taps;
    u[31] = dock_material.tint_strength;
    u
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(theme: &Theme, profile: PerformanceProfile, reduced: bool) -> SceneState<'_> {
        SceneState {
            theme,
            profile,
            time: 1.0,
            reveal: 0.5,
            reduced_transparency: reduced,
            scale: 2.0,
            frame: None,
        }
    }

    #[test]
    fn uniform_matches_shader_layout() {
        let theme = Theme::dark();
        let u = build_uniform(&scene(&theme, PerformanceProfile::Balanced, false), 2736.0, 1824.0, true);
        assert_eq!(u.len(), 32);
        assert_eq!(u[0], 2736.0);
        assert_eq!(u[1], 1824.0);
        assert_eq!(u[3], 2.0);
        assert_eq!(u[27], 0.5);
        assert_eq!(u[28], 1.0); // dark
        assert_eq!(u[30], PerformanceProfile::Balanced.budget().blur_taps as f32);
    }

    #[test]
    fn battery_saver_removes_shadow_and_blur() {
        let theme = Theme::dark();
        let u = build_uniform(&scene(&theme, PerformanceProfile::BatterySaver, false), 1000.0, 1000.0, false);
        assert_eq!(u[25], 0.0); // no shadow
        assert_eq!(u[30], 1.0); // single sample
    }

    #[test]
    fn reduced_transparency_uses_opaque_glass() {
        let theme = Theme::dark();
        let u = build_uniform(&scene(&theme, PerformanceProfile::High, true), 1000.0, 1000.0, false);
        assert_eq!(u[15], 1.0); // opaque tint
        assert_eq!(u[24], 0.0); // no blur radius
        assert_eq!(u[29], 1.0); // reduced flag
    }

    #[test]
    fn layer_sizes_scale_with_dpi() {
        let theme = Theme::dark();
        // Dock is 440 x 72 logical px. At 1x on a 912 px tall screen the half
        // width in y units is 220 / 912.
        let half_1x = 220.0 / 912.0;

        let mut s1 = scene(&theme, PerformanceProfile::Balanced, false);
        s1.scale = 1.0;
        let at_1x = build_uniform(&s1, 1368.0, 912.0, false);
        assert!((at_1x[22] - half_1x).abs() < 1e-4);

        // Same logical size at 2x scale on a 2736x1824 screen gives the same uv rect.
        let mut s2 = scene(&theme, PerformanceProfile::Balanced, false);
        s2.scale = 2.0;
        let at_2x = build_uniform(&s2, 2736.0, 1824.0, false);
        assert!((at_2x[22] - half_1x).abs() < 1e-4);
    }
}
