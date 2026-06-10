use core::slice;
use std::{
    collections::{BTreeMap, HashMap},
    fs::OpenOptions,
    io,
};

use glium::{
    BackfaceCullingMode, Depth, Display, DrawParameters, Frame, IndexBuffer, Program, Surface, VertexBuffer, draw_parameters, glutin::surface::WindowSurface, index::{self, NoIndices}, program::Uniform, texture::{RawImage2d, texture2d}, uniforms::{AsUniformValue, MagnifySamplerFilter, MinifySamplerFilter}
};
use image::{DynamicImage, GenericImage, Rgba, imageops::FilterType::Nearest};
use rusttype::Font;

use crate::{
    MCMimickApp,
    mathutil::{
        Matrix4f, MatrixBetweenSlice, MatrixValues, Normalizable, Vector2f, Vector2i, Vector3f, VectorBetweenSlice
    },
    mesh::{Vertex, WorldMesh},
    player::Player,
    registry::BlockRegistry,
    resource::{FontManager, TextureManager},
    world::{self, CHUNK_LENGTH, CHUNK_WIDTH, Chunk, World},
};

pub struct Camera {
    // perspectives
    pub fov: f32,
    pub zfar: f32,
    pub znear: f32,
    pub position: Vector3f,
    pub direction: Vector3f,
    pub up: Vector3f,
}
impl Camera {
    pub fn update_transform(&mut self, position: Vector3f, direction: Vector3f) {
        self.position = position;
        self.direction = direction;
    }
    pub fn get_perspective_matrix(&self, frame: &Frame) -> [[f32; 4]; 4] {
        let perspective = {
            let (width, height) = frame.get_dimensions();
            let aspect_ratio = height as f32 / width as f32;

            let fov: f32 = self.fov;
            let zfar = self.zfar;
            let znear = self.znear;

            let f = 1.0 / (fov / 2.0).tan();

            [
                [f * aspect_ratio, 0.0, 0.0, 0.0],
                [0.0, f, 0.0, 0.0],
                [0.0, 0.0, (zfar + znear) / (zfar - znear), 1.0],
                [0.0, 0.0, -(2.0 * zfar * znear) / (zfar - znear), 0.0],
            ]
        };
        perspective
    }

    pub fn get_view_matrix(&self) -> [[f32; 4]; 4] {
        let position = self.position.to_slice();
        let d = self.direction.normalize();
        let direction = d.to_slice();
        let up = self.up.to_slice();
        let f = {
            let f = direction;
            let len = f[0] * f[0] + f[1] * f[1] + f[2] * f[2];
            let len = len.sqrt();
            [f[0] / len, f[1] / len, f[2] / len]
        };

        let s = [
            up[1] * f[2] - up[2] * f[1],
            up[2] * f[0] - up[0] * f[2],
            up[0] * f[1] - up[1] * f[0],
        ];

        let s_norm = {
            let len = s[0] * s[0] + s[1] * s[1] + s[2] * s[2];
            let len = len.sqrt();
            [s[0] / len, s[1] / len, s[2] / len]
        };

        let u = [
            f[1] * s_norm[2] - f[2] * s_norm[1],
            f[2] * s_norm[0] - f[0] * s_norm[2],
            f[0] * s_norm[1] - f[1] * s_norm[0],
        ];

        let p = [
            -position[0] * s_norm[0] - position[1] * s_norm[1] - position[2] * s_norm[2],
            -position[0] * u[0] - position[1] * u[1] - position[2] * u[2],
            -position[0] * f[0] - position[1] * f[1] - position[2] * f[2],
        ];

        [
            [s_norm[0], u[0], f[0], 0.0],
            [s_norm[1], u[1], f[1], 0.0],
            [s_norm[2], u[2], f[2], 0.0],
            [p[0], p[1], p[2], 1.0],
        ]
    }
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            fov: 3.141592 / 3.0,
            zfar: 1024.0,
            znear: 0.1,

            position: Vector3f::new(0.0, 4.0, 0.0),
            direction: Vector3f::new(1.0, -1.0, 1.0),
            up: Vector3f::new(0.0, 1.0, 0.0),
        }
    }
}
pub struct RenderSettings {
    /// in chunks
    pub vision_distance: i32,
}
impl RenderSettings {
    pub fn new(vision_distance: i32) -> Self {
        Self { vision_distance }
    }
}
/// GameRenderer 负责游戏中全局的渲染管理。它包含:
/// WorldRenderer: 世界内容的绘制，方块，实体等。
/// GUIRenderer: gui的绘制
pub struct GameRenderer {
    programs: BTreeMap<String, Program>,
    world_renderer: WorldRenderer,
    gui_renderer:GUIRenderer,
    pub display: glium::Display<WindowSurface>,
}
impl GameRenderer {
    pub fn new(display: glium::Display<WindowSurface>) -> Self {
        let mut gr = Self {
            programs: BTreeMap::new(),
            world_renderer: WorldRenderer::new(),
            display: display,
            gui_renderer: GUIRenderer::new(),
        };
        // load shaders
        let shader_paths=[
            "world",
            "blit"
        ];
        for shpath in shader_paths {
            let vertex_shader_src = std::fs::read_to_string("shaders/".to_string()+shpath+".vsh").expect("failed to open the vsh file");
            let fragment_shader_src = std::fs::read_to_string("shaders/".to_string()+shpath+".fsh").expect("failed to open the fsh file");
            let program =
                Program::from_source(&gr.display, &vertex_shader_src, &fragment_shader_src, None)
                    .expect("failed creating the shader program");
            gr.set_program(shpath, program);
        }

        gr
    }
    pub fn set_program(&mut self, name: &str, program: Program) {
        self.programs.insert(name.to_string(), program);
    }
    pub fn get_program(&self, name: &str) -> Option<&Program> {
        self.programs.get(name)
    }
    pub fn update_camera(&mut self, position: Vector3f, direction: Vector3f) {
        self.world_renderer
            .camera
            .update_transform(position, direction);
    }
    pub fn render(
        &mut self,
        texture_manager: &TextureManager,
        block_registry: &BlockRegistry,
        world: &mut World,
        player: &Player,
        render_settings: &RenderSettings,
        font_manager:&FontManager
    ) {
        let mut frame = self.display.draw();
        frame.clear_color_and_depth((0., 0., 0., 1.), 1.0);
        // 世界渲染部分
        self.world_renderer.render(
            &mut frame,
            &mut self.display,
            texture_manager,
            &self.programs,
            block_registry,
            world,
            player,
            render_settings,
        );
        // gui
        self.gui_renderer.render(&mut frame, &mut self.display, font_manager, &self.programs);
        frame.finish().expect("failed creating frame");
    }
}
/// 存储vertex buffer和index buffer的结构
struct ChunkBuffer {
    vertex_buffer: VertexBuffer<Vertex>,
    index_buffer: IndexBuffer<u16>,
}
impl ChunkBuffer {
    fn create_buffers(display: &glium::Display<WindowSurface>,verts: &Vec<Vertex>,indices: &Vec<u16>)->(VertexBuffer<Vertex>, IndexBuffer<u16>){
        let vertex_buffer =
            glium::VertexBuffer::new(display, &verts).expect("failed creating vertex buffer");
        let index_buffer = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::TrianglesList,
            &indices,
        )
        .expect("failed to create index buffer");
    (vertex_buffer,index_buffer)
    }
    pub fn new(display: &glium::Display<WindowSurface>,verts: &Vec<Vertex>,indices: &Vec<u16>)->Self{
        let (vertex_buffer,index_buffer)=Self::create_buffers(display, verts, indices);
        Self { vertex_buffer, index_buffer }
    }
    pub fn reload(&mut self,display: &glium::Display<WindowSurface>,verts: &Vec<Vertex>,indices: &Vec<u16>){
        let (vertex_buffer,index_buffer)=Self::create_buffers(display, verts, indices);
        self.vertex_buffer=vertex_buffer;
        self.index_buffer=index_buffer;
    }
    pub fn from_buffers(vertex_buffer: VertexBuffer<Vertex>, index_buffer: IndexBuffer<u16>)->Self {
        
        Self { vertex_buffer, index_buffer }
    }
}
/// WorldRenderer 用于绘制世界中的物体
pub struct WorldRenderer {
    time: f32,
    // camera
    camera: Camera,
    // mesh
    world_mesh: WorldMesh,
    // chunk buffer
    chunk_buffers: HashMap<Vector2i, ChunkBuffer>,
    // light
    light_direction: Vector3f,
}
impl WorldRenderer {
    pub fn new() -> Self {
        Self {
            time: 0.0,
            camera: Camera::default(),
            world_mesh: WorldMesh::new(),
            light_direction: Vector3f::new(-1.0, -1.0, -1.0).normalize(),
            chunk_buffers: HashMap::new(),
        }
    }
    pub fn render(
        &mut self,
        frame: &mut glium::Frame,
        display: &glium::Display<WindowSurface>,
        texture_manager: &TextureManager,
        programs: &BTreeMap<String, Program>,
        block_registry: &BlockRegistry,
        world: &mut World,
        player: &Player,
        render_settings: &RenderSettings,
    ) {
        self.time += 0.01;

        let perspective_matrix = self.camera.get_perspective_matrix(&frame);
        let view_matrix = self.camera.get_view_matrix();
        let textarr = texture_manager
            .get_texture_array(display)
            .sampled()
            .magnify_filter(MagnifySamplerFilter::Nearest)
            .minify_filter(MinifySamplerFilter::Nearest)
            .wrap_function(glium::uniforms::SamplerWrapFunction::Repeat);
        //texture_manager.get_sampler().expect("failed to find the texture");
        let parameters = DrawParameters {
            depth: Depth {
                test: draw_parameters::DepthTest::IfLess,
                write: true,
                ..Default::default()
            },
            backface_culling: glium::BackfaceCullingMode::CullCounterClockwise,
            ..Default::default()
        };

        let mut chunk_meshs = self.world_mesh.get_mesh(
            world,
            player,
            texture_manager,
            block_registry,
            render_settings,
        );
        for chunk in chunk_meshs {
            let transform_matrix = Matrix4f::id().translate(
                (chunk.get_position().get_x() * CHUNK_WIDTH) as f32,
                0.0,
                (chunk.get_position().get_y() * CHUNK_LENGTH) as f32,
            );
            // 获取对应的chunk buffer
            let chunk_buffer=self.chunk_buffers.entry(chunk.get_position()).or_insert_with(||{
                    // 可能区块还没有上传
                    // 后面不用再上传了
                    chunk.clear_dirty();
                    let verts = chunk.get_verts();
                    let indices = chunk.get_indices();
                    ChunkBuffer::new(display,verts, indices)
                });
            if chunk.is_dirty() {
                // 重新上传 来自ChunkMesh的数据到 buffers
                let verts = chunk.get_verts();
                let indices = chunk.get_indices();
                chunk_buffer.reload(display, verts, indices);
                chunk.clear_dirty();
            }
            frame
                .draw(
                    &chunk_buffer.vertex_buffer,
                    &chunk_buffer.index_buffer,
                    programs
                        .get("world")
                        .expect("failed to find the shader program"),
                    &uniform! {
                        transform: transform_matrix.to_slice(),
                        perspective: perspective_matrix,
                        view: view_matrix,
                        text: textarr,
                    light_direction:self.light_direction.clone().to_slice()
                    },
                    &parameters,
                )
                .expect("failed to draw the frame");
        }
    }
}

struct TextRenderer{
}
impl TextRenderer {
    fn new()->Self{
        Self {  }
    }
    fn draw_text(&mut self, text:&str, position:Vector2f, size:f32, frame:&mut Frame, display:&Display<WindowSurface>, font_manager:&FontManager, programs:&BTreeMap<String,Program>){
        let font=font_manager.get_font(0);
        // Desired font pixel height
        let height: f32 = size; 
        let pixel_height = height.ceil() as usize;

        let scale = rusttype::Scale {
            x: height,
            y: height,
        };

        // The origin of a line of text is at the baseline (roughly where
        // non-descending letters sit). We don't want to clip the text, so we shift
        // it down with an offset when laying it out. v_metrics.ascent is the
        // distance between the baseline and the highest edge of any glyph in
        // the font. That's enough to guarantee that there's no clipping.
        let v_metrics = font.v_metrics(scale);
        let offset = rusttype::point(0.0, v_metrics.ascent);

        // Glyphs to draw for "RustType". Feel free to try other strings.
        let glyphs: Vec<_> = font.layout(text, scale, offset).collect();
            // work out the layout size
        let glyphs_height = (v_metrics.ascent - v_metrics.descent).ceil() as u32;
        let (glyphs_width, min_x, min_y) = {
            let min_x = glyphs
                .first()
                .map(|g| g.pixel_bounding_box().unwrap().min.x)
                .unwrap();
            let max_x = glyphs
                .last()
                .map(|g| g.pixel_bounding_box().unwrap().max.x)
                .unwrap();
            let min_y = glyphs
                .iter()
                .filter_map(|g| g.pixel_bounding_box().map(|bb| bb.min.y))
                .min()
                .unwrap_or(0);
            ((max_x - min_x) as u32, min_x, min_y)
        };

        let mut text_image=DynamicImage::new_rgba8(glyphs_width+10, glyphs_height+10).to_rgba8();
        text_image.fill(0);
        let text_color=(255,255,255);
        for g in glyphs {
            if let Some(bb) = g.pixel_bounding_box() {
                g.draw(|x, y, v| {
                    text_image.put_pixel((x as i32 + bb.min.x - min_x) as u32, (y as i32 + bb.min.y - min_y) as u32, Rgba([text_color.0,text_color.1,text_color.2,(v*255.0) as u8]));
                })
            }
        }
        let screen_dimensions=frame.get_dimensions();
        let text_pos=(position.get_x()/screen_dimensions.0 as f32,position.get_y()/screen_dimensions.1 as f32);
        let text_size=(glyphs_width as f32/screen_dimensions.0 as f32,glyphs_height as f32/screen_dimensions.1 as f32);
        let vertices=vec![
            Vertex::new(text_pos.0, text_pos.1, 0.0, [1.0,1.0,1.0,1.0], [0.0,1.0], [0.0,0.0,1.0], 0),
            Vertex::new(text_pos.0+text_size.0, text_pos.1, 0.0, [1.0,1.0,1.0,1.0], [1.0,1.0], [0.0,0.0,1.0], 0),
            Vertex::new(text_pos.0+text_size.0, text_pos.1-text_size.1, 0.0, [1.0,1.0,1.0,1.0], [1.0,0.0], [0.0,0.0,1.0], 0),
            Vertex::new(text_pos.0+text_size.0, text_pos.1-text_size.1, 0.0, [1.0,1.0,1.0,1.0], [1.0,0.0], [0.0,0.0,1.0], 0),
            Vertex::new(text_pos.0, text_pos.1-text_size.1, 0.0, [1.0,1.0,1.0,1.0], [0.0,0.0], [0.0,0.0,1.0], 0),
            Vertex::new(text_pos.0, text_pos.1, 0.0, [1.0,1.0,1.0,1.0], [0.0,1.0], [0.0,0.0,1.0], 0),
        ];
        let vertexbuffer=VertexBuffer::new(display, &vertices).unwrap();
        frame.draw(&vertexbuffer, &index::NoIndices(index::PrimitiveType::TrianglesList), programs.get("blit").unwrap(), &uniform! {
            text:texture2d::Texture2d::new(display,RawImage2d::from_raw_rgba_reversed(&text_image, text_image.dimensions())).unwrap()
        }, &DrawParameters{
            depth:Depth { test: glium::DepthTest::Overwrite, write: false, ..Default::default() },
            blend: glium::Blend::alpha_blending(),
            backface_culling:BackfaceCullingMode::CullingDisabled,
            ..Default::default()
        }).unwrap();
        
    }
}
pub struct GUIRenderer{
    text_renderer:TextRenderer
}
impl GUIRenderer {
    pub fn new()->Self{
        Self {
            text_renderer: TextRenderer::new(),
        }
    }
    pub fn render(&mut self, frame:&mut Frame, display:&Display<WindowSurface>,font_manager:&FontManager,programs:&BTreeMap<String,Program>) {
        let frame_size=frame.get_dimensions();
        self.text_renderer.draw_text("MCMimick", Vector2f::new(-(frame_size.0 as f32), (frame_size.1 as f32)), 120., frame, display, font_manager, programs);
    }
}
