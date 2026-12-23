use egui::epaint::Vertex;
use miniquad::{
    Backend, Bindings, BlendFactor, BlendState, BlendValue, BufferLayout, BufferSource, BufferType,
    BufferUsage, Equation, Pipeline, PipelineParams, RawId, RenderingBackend, ShaderSource,
    TextureId, UniformsSource, VertexAttribute, VertexFormat,
};

/// A callback function that can be used to compose an [`egui::PaintCallback`] for custom rendering
/// with [`egui-miniquad`].
///
/// The callback is passed, the [`egui::PaintCallbackInfo`] and the [`GraphicsContext`] which can be used to
/// access the OpenGL context.
///
/// # Example
///
/// See the [`custom3d_glow`](https://github.com/emilk/egui/blob/master/crates/egui_demo_app/src/apps/custom3d_wgpu.rs) demo source for a detailed usage example.
pub struct CallbackFn {
    #[allow(clippy::type_complexity)]
    f: Box<dyn Fn(egui::PaintCallbackInfo, &mut dyn RenderingBackend) + Sync + Send>,
}

impl CallbackFn {
    pub fn new(
        callback: impl Fn(egui::PaintCallbackInfo, &mut dyn RenderingBackend) + Sync + Send + 'static,
    ) -> Self {
        let f = Box::new(callback);
        CallbackFn { f }
    }
}

/// một đoạn vẽ: khung cắt (điểm ảnh, gốc dưới trái), ảnh, chỉ số đầu, số chỉ số
struct Job {
    clip: (i32, i32, i32, i32),
    texture: miniquad::TextureId,
    start: usize,
    count: usize,
}

/// số cặp bộ đệm xoay vòng, đủ để không ghi vào bộ đệm GPU còn đang đọc của khung trước
const RING: usize = 6;

pub struct Painter {
    pipeline: Pipeline,
    bindings: Bindings,
    textures: std::collections::HashMap<egui::TextureId, miniquad::TextureId>,
    ring: Vec<(miniquad::BufferId, miniquad::BufferId, usize, usize)>,
    pos: usize,
    verts: Vec<Vertex>,
    idx: Vec<u16>,
    jobs: Vec<Job>,
}

fn buffers(
    ctx: &mut dyn RenderingBackend,
    nv: usize,
    ni: usize,
) -> (miniquad::BufferId, miniquad::BufferId, usize, usize) {
    let v = ctx.new_buffer(
        BufferType::VertexBuffer,
        BufferUsage::Stream,
        BufferSource::empty::<Vertex>(nv),
    );
    let i = ctx.new_buffer(
        BufferType::IndexBuffer,
        BufferUsage::Stream,
        BufferSource::empty::<u16>(ni),
    );
    (v, i, nv, ni)
}

impl Painter {
    pub fn new(ctx: &mut dyn RenderingBackend) -> Painter {
        let source = match ctx.info().backend {
            Backend::Metal => unimplemented!(),
            Backend::OpenGl => ShaderSource::Glsl {
                vertex: shader::VERTEX,
                fragment: shader::FRAGMENT,
            },
        };
        let shader = ctx.new_shader(source, shader::meta());

        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("a_pos", VertexFormat::Float2),
                VertexAttribute::new("a_tc", VertexFormat::Float2),
                VertexAttribute::new("a_srgba", VertexFormat::Byte4),
            ],
            shader.expect("couldn't make shader"),
            PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                cull_face: miniquad::CullFace::Nothing,
                ..Default::default()
            },
        );

        let ring: Vec<_> = (0..RING).map(|_| buffers(ctx, 8192, 16384)).collect();
        let (vertex_buffer, index_buffer) = (ring[0].0, ring[0].1);

        let white_texture = ctx.new_texture_from_rgba8(1, 1, &[255, 255, 255, 255]);

        let bindings = Bindings {
            vertex_buffers: vec![vertex_buffer],
            index_buffer,
            images: vec![white_texture],
        };

        Painter {
            pipeline,
            bindings,
            textures: Default::default(),
            ring,
            pos: 0,
            verts: vec![],
            idx: vec![],
            jobs: vec![],
        }
    }

    pub fn set_texture(
        &mut self,
        ctx: &mut dyn RenderingBackend,
        tex_id: egui::TextureId,
        delta: &egui::epaint::ImageDelta,
    ) {
        let [w, h] = delta.image.size();
        let filter = match delta.options.magnification {
            egui::TextureFilter::Nearest => miniquad::FilterMode::Nearest,
            egui::TextureFilter::Linear => miniquad::FilterMode::Linear,
        };

        if let Some([x, y]) = delta.pos {
            // Partial update
            if let Some(texture) = self.textures.get(&tex_id) {
                match &delta.image {
                    egui::ImageData::Color(image) => {
                        assert_eq!(
                            image.width() * image.height(),
                            image.pixels.len(),
                            "Mismatch between texture size and texel count"
                        );
                        let data: &[u8] = bytemuck::cast_slice(image.pixels.as_ref());
                        ctx.texture_update_part(*texture, x as _, y as _, w as _, h as _, data);
                    }
                    egui::ImageData::Font(image) => {
                        assert_eq!(
                            image.width() * image.height(),
                            image.pixels.len(),
                            "Mismatch between texture size and texel count"
                        );

                        let data: Vec<u8> = image
                            .srgba_pixels(None)
                            .flat_map(|a| a.to_array())
                            .collect();

                        ctx.texture_update_part(*texture, x as _, y as _, w as _, h as _, &data);
                    }
                }
            } else {
                eprintln!("Failed to find egui texture {tex_id:?}");
            }
        } else {
            // New texture (or full update).
            let params = miniquad::TextureParams {
                format: miniquad::TextureFormat::RGBA8,
                wrap: miniquad::TextureWrap::Clamp,
                min_filter: filter,
                mag_filter: filter,
                width: w as _,
                height: h as _,
                ..Default::default()
            };

            let texture = match &delta.image {
                egui::ImageData::Color(image) => {
                    assert_eq!(
                        image.width() * image.height(),
                        image.pixels.len(),
                        "Mismatch between texture size and texel count"
                    );
                    let data: &[u8] = bytemuck::cast_slice(image.pixels.as_ref());
                    ctx.new_texture_from_data_and_format(data, params)
                }
                egui::ImageData::Font(image) => {
                    assert_eq!(
                        image.width() * image.height(),
                        image.pixels.len(),
                        "Mismatch between texture size and texel count"
                    );

                    let data: Vec<u8> = image
                        .srgba_pixels(None)
                        .flat_map(|a| a.to_array())
                        .collect();

                    ctx.new_texture_from_data_and_format(&data, params)
                }
            };

            let previous = self.textures.insert(tex_id, texture);
            if let Some(previous) = previous {
                ctx.delete_texture(previous);
            }
        }
    }

    pub fn free_texture(&mut self, ctx: &mut dyn RenderingBackend, tex_id: egui::TextureId) {
        if let Some(old_tex) = self.textures.remove(&tex_id) {
            ctx.delete_texture(old_tex);
        }
    }

    pub fn paint_and_update_textures(
        &mut self,
        ctx: &mut dyn RenderingBackend,
        primtives: Vec<egui::ClippedPrimitive>,
        textures_delta: &egui::TexturesDelta,
        egui_ctx: &egui::Context,
    ) {
        for (id, image_delta) in &textures_delta.set {
            self.set_texture(ctx, *id, image_delta);
        }

        self.paint(ctx, primtives, egui_ctx);

        for &id in &textures_delta.free {
            self.free_texture(ctx, id);
        }
    }

    /// [sửa cho Đệ Nhất Ngư Tông] Bản gốc ghi đè cùng một bộ đệm trước mỗi lệnh vẽ trong cùng khung hình.
    /// Ở đây gom mọi lưới của khung hình rồi ghi một lần.
    pub fn paint(
        &mut self,
        ctx: &mut dyn RenderingBackend,
        primtives: Vec<egui::ClippedPrimitive>,
        egui_ctx: &egui::Context,
    ) {
        let (width, height) = miniquad::window::screen_size();
        let ppp = egui_ctx.pixels_per_point();
        for egui::ClippedPrimitive {
            clip_rect,
            primitive,
        } in primtives
        {
            match primitive {
                egui::epaint::Primitive::Mesh(mesh) => {
                    let texture = match mesh.texture_id {
                        egui::TextureId::Managed(id) => match self.textures.get(&mesh.texture_id) {
                            Some(tex) => *tex,
                            None => {
                                eprintln!("Texture {id:?} not found");
                                continue;
                            }
                        },
                        egui::TextureId::User(id) => {
                            TextureId::from_raw_id(RawId::OpenGl(id as _))
                        }
                    };
                    let x0 = (ppp * clip_rect.min.x).clamp(0.0, width);
                    let y0 = (ppp * clip_rect.min.y).clamp(0.0, height);
                    let x1 = (ppp * clip_rect.max.x).clamp(x0, width).round() as i32;
                    let y1 = (ppp * clip_rect.max.y).clamp(y0, height).round() as i32;
                    let (x0, y0) = (x0.round() as i32, y0.round() as i32);
                    let clip = (x0, height as i32 - y1, x1 - x0, y1 - y0);
                    // TODO: support u32 indices in miniquad and just use "mesh.indices" without a need for `split_to_u16`
                    for mesh in mesh.split_to_u16() {
                        if self.verts.len() + mesh.vertices.len() > 65535 {
                            self.flush(ctx, egui_ctx);
                        }
                        let base = self.verts.len() as u16;
                        let start = self.idx.len();
                        self.verts.extend_from_slice(&mesh.vertices);
                        self.idx.extend(mesh.indices.iter().map(|i| i + base));
                        let count = mesh.indices.len();
                        match self.jobs.last_mut() {
                            Some(j) if j.clip == clip && j.texture == texture => j.count += count,
                            _ => self.jobs.push(Job {
                                clip,
                                texture,
                                start,
                                count,
                            }),
                        }
                    }
                }
                egui::epaint::Primitive::Callback(callback) => {
                    self.flush(ctx, egui_ctx);
                    ctx.begin_default_pass(miniquad::PassAction::Nothing);
                    let info = egui::PaintCallbackInfo {
                        viewport: callback.rect,
                        clip_rect,
                        pixels_per_point: ppp,
                        screen_size_px: [width.round() as _, height.round() as _],
                    };

                    if let Some(callback) = callback.callback.downcast_ref::<CallbackFn>() {
                        (callback.f)(info, ctx);
                    } else {
                        eprintln!(
                            "Warning: Unsupported render callback. Expected egui_miniquad::CallbackFn"
                        );
                    }
                    ctx.end_render_pass();
                }
            }
        }
        self.flush(ctx, egui_ctx);
    }

    fn flush(&mut self, ctx: &mut dyn RenderingBackend, egui_ctx: &egui::Context) {
        if self.idx.is_empty() {
            self.verts.clear();
            self.jobs.clear();
            return;
        }
        self.pos = (self.pos + 1) % RING;
        let (nv, ni) = (self.verts.len(), self.idx.len());
        if self.ring[self.pos].2 < nv || self.ring[self.pos].3 < ni {
            let old = self.ring[self.pos];
            ctx.delete_buffer(old.0);
            ctx.delete_buffer(old.1);
            self.ring[self.pos] = buffers(
                ctx,
                nv.next_power_of_two().max(old.2),
                ni.next_power_of_two().max(old.3),
            );
        }
        let (vb, ib, _, _) = self.ring[self.pos];
        ctx.buffer_update(vb, BufferSource::slice(&self.verts));
        ctx.buffer_update(ib, BufferSource::slice(&self.idx));
        self.bindings.vertex_buffers[0] = vb;
        self.bindings.index_buffer = ib;

        ctx.begin_default_pass(miniquad::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        let (width, height) = miniquad::window::screen_size();
        let ppp = egui_ctx.pixels_per_point();
        ctx.apply_uniforms(UniformsSource::table(&shader::Uniforms {
            u_screen_size: (width / ppp, height / ppp),
        }));
        let mut bound = false;
        for j in &self.jobs {
            if !bound || self.bindings.images[0] != j.texture {
                self.bindings.images[0] = j.texture;
                ctx.apply_bindings(&self.bindings);
                bound = true;
            }
            ctx.apply_scissor_rect(j.clip.0, j.clip.1, j.clip.2, j.clip.3);
            ctx.draw(j.start as i32, j.count as i32, 1);
        }
        ctx.end_render_pass();
        self.verts.clear();
        self.idx.clear();
        self.jobs.clear();
    }
}

mod shader {
    use miniquad::{ShaderMeta, UniformBlockLayout, UniformDesc, UniformType};

    pub const VERTEX: &str = r#"
    #version 100
    uniform vec2 u_screen_size;

    attribute vec2 a_pos;
    attribute vec2 a_tc;
    attribute vec4 a_srgba;

    varying vec2 v_tc;
    varying vec4 v_rgba_in_gamma;

    void main() {
        gl_Position = vec4(
            2.0 * a_pos.x / u_screen_size.x - 1.0,
            1.0 - 2.0 * a_pos.y / u_screen_size.y,
            0.0,
            1.0);
            v_rgba_in_gamma = a_srgba / 255.0;
            v_tc = a_tc;
    }
    "#;

    pub const FRAGMENT: &str = r#"
    #version 100
    uniform sampler2D u_sampler;
    precision highp float;

    varying vec2 v_tc;
    varying vec4 v_rgba_in_gamma;

    void main() {
        vec4 texture_in_gamma = texture2D(u_sampler, v_tc);
        gl_FragColor = v_rgba_in_gamma * texture_in_gamma;
    }
    "#;

    pub fn meta() -> ShaderMeta {
        ShaderMeta {
            images: vec!["u_sampler".to_string()],
            uniforms: UniformBlockLayout {
                uniforms: vec![UniformDesc::new("u_screen_size", UniformType::Float2)],
            },
        }
    }

    #[repr(C)]
    #[derive(Debug)]
    pub struct Uniforms {
        pub u_screen_size: (f32, f32),
    }
}
