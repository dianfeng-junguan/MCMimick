use core::slice;
use std::{
    collections::{BTreeMap, HashMap},
    f32::consts::PI,
    fs::OpenOptions,
    io, vec,
};

use glium::{
    BackfaceCullingMode, Blend, Depth, DrawParameters, Frame, IndexBuffer, Program, Surface, VertexBuffer, draw_parameters, glutin::{display::Display, surface::WindowSurface}, index::PrimitiveType, program::Uniform, texture::texture2d, uniforms::{AsUniformValue, MagnifySamplerFilter, MinifySamplerFilter}, vertex,
};
use image::{Primitive, imageops::FilterType::Nearest};

use crate::{
    MCMimickApp, mathutil::{
        Matrix4f, MatrixBetweenSlice, MatrixOperations, MatrixValues, Normalizable, Vector2i, Vector3f, VectorBetweenSlice,
    }, mesh::{Vertex, WorldMesh}, player::{Player, RaycastHitResult}, registry::BlockRegistry, resource::TextureManager, utils::Identifier, world::{self, CHUNK_LENGTH, CHUNK_WIDTH, Chunk, World},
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
pub struct ShaderRegistry {
    programs: BTreeMap<Identifier, Program>,
}
impl ShaderRegistry {
    pub fn new() -> Self {
        Self {
            programs: BTreeMap::new(),
        }
    }
    pub fn set_program(&mut self, id: Identifier, program: Program) {
        self.programs.insert(id, program);
    }
    pub fn get_program(&self, id: Identifier) -> Option<&Program> {
        self.programs.get(&id)
    }
}
/// GameRenderer 负责游戏中全局的渲染管理。它包含:
/// WorldRenderer: 世界内容的绘制，方块，实体等。
/// GUIRenderer: gui的绘制
pub struct GameRenderer {
    shader_manager: ShaderRegistry,
    world_renderer: WorldRenderer,

    pub display: glium::Display<WindowSurface>,
}
impl GameRenderer {
    pub fn new(display: glium::Display<WindowSurface>) -> Self {
        let mut gr = Self {
            shader_manager: ShaderRegistry::new(),
            world_renderer: WorldRenderer::new(),
            display: display,
        };
        // load shaders
        let shader_names = [
            "position_color_tex_normal",
            "position_color_tex",
            "position_color",
        ];
        for shader in shader_names {
            let vertex_shader_file = OpenOptions::new()
                .read(true)
                .open(String::from("shaders/") + shader + ".vsh")
                .expect("failed to open the vsh file");
            let fragment_shader_file = OpenOptions::new()
                .read(true)
                .open(String::from("shaders/") + shader + ".fsh")
                .expect("failed to open the fsh file");
            let vertex_shader_src =
                io::read_to_string(vertex_shader_file).expect("failed to read the vsh file");
            let fragment_shader_src =
                io::read_to_string(fragment_shader_file).expect("failed to read the fsh file");
            let program =
                Program::from_source(&gr.display, &vertex_shader_src, &fragment_shader_src, None)
                    .expect("failed creating the shader program");
            gr.shader_manager
                .set_program(Identifier::new(shader), program);
        }

        gr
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
    ) {
        let mut frame = self.display.draw();
        frame.clear_color_and_depth((0., 0., 0., 1.), 1.0);
        // 世界渲染部分
        self.world_renderer.render(
            &mut frame,
            &mut self.display,
            texture_manager,
            &self.shader_manager,
            block_registry,
            world,
            player,
            render_settings,
        );
        // gui

        frame.finish().expect("failed creating frame");
    }
}
/// 存储vertex buffer和index buffer的结构
struct ChunkBuffer {
    vertex_buffer: VertexBuffer<Vertex>,
    index_buffer: IndexBuffer<u16>,
}
impl ChunkBuffer {
    fn create_buffers(
        display: &glium::Display<WindowSurface>,
        verts: &Vec<Vertex>,
        indices: &Vec<u16>,
    ) -> (VertexBuffer<Vertex>, IndexBuffer<u16>) {
        let vertex_buffer =
            glium::VertexBuffer::new(display, &verts).expect("failed creating vertex buffer");
        let index_buffer = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::TrianglesList,
            &indices,
        )
        .expect("failed to create index buffer");
        (vertex_buffer, index_buffer)
    }
    pub fn new(
        display: &glium::Display<WindowSurface>,
        verts: &Vec<Vertex>,
        indices: &Vec<u16>,
    ) -> Self {
        let (vertex_buffer, index_buffer) = Self::create_buffers(display, verts, indices);
        Self {
            vertex_buffer,
            index_buffer,
        }
    }
    pub fn reload(
        &mut self,
        display: &glium::Display<WindowSurface>,
        verts: &Vec<Vertex>,
        indices: &Vec<u16>,
    ) {
        let (vertex_buffer, index_buffer) = Self::create_buffers(display, verts, indices);
        self.vertex_buffer = vertex_buffer;
        self.index_buffer = index_buffer;
    }
    pub fn from_buffers(
        vertex_buffer: VertexBuffer<Vertex>,
        index_buffer: IndexBuffer<u16>,
    ) -> Self {
        Self {
            vertex_buffer,
            index_buffer,
        }
    }
}
// 存储各种绘制参数，不包括需要的资源
pub struct RenderPipeline {
    pub name: Identifier,
    pub depth: Depth,
    pub backface_culling: BackfaceCullingMode,
    pub vertex_shader: Identifier,
    pub fragment_shader: Identifier,
    pub primitive_type: PrimitiveType,
}
impl RenderPipeline {
    pub fn new(
        name: Identifier,
        depth: Depth,
        backface_culling: BackfaceCullingMode,
        vertex_shader: Identifier,
        fragment_shader: Identifier,
        primitive_type: PrimitiveType,
    ) -> Self {
        Self {
            name,
            depth,
            backface_culling,
            vertex_shader,
            fragment_shader,
            primitive_type,
        }
    }
    pub fn to_draw_parameters(&self) -> DrawParameters {
        DrawParameters {
            depth: self.depth,
            backface_culling: self.backface_culling,
            ..Default::default()
        }
    }
}
pub struct SkyBoxRenderer {
    skybox_renderpipeline: RenderPipeline,
    verts: Vec<PositionColorTexVertex>,
    indices: Vec<u16>,
}
#[derive(Clone, Copy)]
struct PositionColorTexVertex {
    position: [f32; 3],
    color: [f32; 4],
    uv: [f32; 2],
}
implement_vertex!(PositionColorTexVertex, position, color, uv);
impl SkyBoxRenderer {
    pub fn new() -> Self {
        let sky_color = [0.0, 162.0 / 255.0, 232.0 / 255.0, 1.0];
        let mut verts = vec![];
        let mut inds = vec![];
        let segment_count = 64;
        let r = 16.0;
        // 天空球
        for la in 0..segment_count {
            let u1 = la as f32 / segment_count as f32;
            let u2 = (la + 1) as f32 / segment_count as f32;
            let theta1 = 2.0 * PI * u1;
            let theta2 = 2.0 * PI * u2;
            for lo in 0..segment_count {
                let v1 = lo as f32 / segment_count as f32;
                let v2 = (lo + 1) as f32 / segment_count as f32;
                let phi1 = PI * v1 - PI / 2.0;
                let phi2 = PI * v2 - PI / 2.0;
                let factor = v1 * 0.8 + (1.0 - v1) * 1.0;
                fn sphere_vert(
                    r: f32,
                    u: f32,
                    v: f32,
                    theta: f32,
                    phi: f32,
                    sky_color: [f32; 4],
                    factor: f32,
                ) -> PositionColorTexVertex {
                    PositionColorTexVertex {
                        position: [
                            r * theta.cos() * phi.cos(),
                            r * phi.sin(),
                            r * theta.sin() * phi.cos(),
                        ],
                        color: [
                            sky_color[0] * factor,
                            sky_color[1] * factor,
                            sky_color[2] * factor,
                            sky_color[3],
                        ],
                        uv: [u, v],
                    }
                }
                verts.push(sphere_vert(r, u1, v1, theta1, phi1, sky_color, factor));
                verts.push(sphere_vert(r, u1, v2, theta1, phi2, sky_color, factor));
                verts.push(sphere_vert(r, u2, v2, theta2, phi2, sky_color, factor));
                verts.push(sphere_vert(r, u1, v1, theta1, phi1, sky_color, factor));
                verts.push(sphere_vert(r, u2, v2, theta2, phi2, sky_color, factor));
                verts.push(sphere_vert(r, u2, v1, theta2, phi1, sky_color, factor));
                for l in 0..6 {
                    inds.push((la * 6 * segment_count + lo * 6 + l) as u16);
                }
            }
        }
        Self {
            skybox_renderpipeline: RenderPipeline::new(
                Identifier::new("skybox_renderpipeline"),
                Depth {
                    test: glium::DepthTest::Overwrite,
                    write: false,
                    range: (0.0, 0.0),
                    clamp: draw_parameters::DepthClamp::NoClamp,
                },
                BackfaceCullingMode::CullingDisabled,
                Identifier::new("position_color_tex"),
                Identifier::new("position_color_tex"),
                PrimitiveType::TrianglesList,
            ),
            verts: verts,
            indices: inds,
        }
    }
    pub fn render(
        &mut self,
        frame: &mut glium::Frame,
        display: &glium::Display<WindowSurface>,
        world: &World,
        render_settings: &RenderSettings,
        programs: &ShaderRegistry,
        camera: &Camera,
    ) {
        let pipeline = &self.skybox_renderpipeline;
        let parameter = DrawParameters {
            depth: pipeline.depth,
            backface_culling: pipeline.backface_culling,
            ..Default::default()
        };
        let campos = camera.position.clone();
        let transform = Matrix4f::id().translate(campos.get_x(), campos.get_y(), campos.get_z());
        let perspective_matrix = camera.get_perspective_matrix(&frame);
        let view_matrix = camera.get_view_matrix();

        let program = programs
            .get_program(pipeline.vertex_shader.clone())
            .expect("cannot find shader needed by skybox");
        let vertex_buffer =
            glium::VertexBuffer::new(display, &self.verts).expect("failed creating vertex buffer");
        let index_buffer = IndexBuffer::new(display, pipeline.primitive_type, &self.indices)
            .expect("failed to create index buffer");
        frame
            .draw(
                &vertex_buffer,
                &index_buffer,
                program,
                &uniform! {
                    transform: transform.to_slice(),
                    perspective: perspective_matrix,
                    view: view_matrix,
                },
                &parameter,
            )
            .expect("failed to render skybox");
    }
}
#[derive(Clone, Copy)]
struct SelectBoxRendererVertex {
    position: [f32; 3],
    color: [f32; 4],
}
implement_vertex!(SelectBoxRendererVertex, position, color);
struct SelectBoxRenderer {
    pipeline: RenderPipeline,
    verts: Vec<SelectBoxRendererVertex>,
    inds: Vec<u16>,
}
impl SelectBoxRenderer {
    pub fn new() -> Self {
        Self {
            pipeline: RenderPipeline::new(
                Identifier::new("select_box_renderer"),
                Depth {
                    test: glium::DepthTest::IfLessOrEqual,
                    write: true,
                    ..Default::default()
                },
                BackfaceCullingMode::CullClockwise,
                Identifier::new("position_color"),
                Identifier::new("position_color"),
                PrimitiveType::TrianglesList,
            ),
            verts: vec![
                SelectBoxRendererVertex {
                    position: [-0.0125, -0.0125, -0.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [-0.0125, -0.0125, 1.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [1.0125, -0.0125, -0.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [1.0125, -0.0125, 1.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [-0.0125, 1.0125, -0.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [-0.0125, 1.0125, 1.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [1.0125, 1.0125, -0.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
                SelectBoxRendererVertex {
                    position: [1.0125, 1.0125, 1.0125],
                    color: [1.0, 1.0, 1.0, 0.25],
                },
            ],
            inds: vec![
                0, 1, 2, 
                1, 3, 2, 
                4, 6, 5, 
                5, 6, 7, 
                0, 6, 4, 
                0, 2, 6, 
                0, 4, 5, 
                0, 5, 1, 
                1, 5, 7, 
                1, 7, 3, 
                2, 3, 6, 
                3, 7, 6
            ],
        }
    }
    pub fn render(
        &self,
        frame: &mut glium::Frame,
        display: &glium::Display<WindowSurface>,
        programs: &ShaderRegistry,
        camera: &Camera,
        world: &World,
        hitres: &RaycastHitResult,
    ) {
        let perspective_matrix = camera.get_perspective_matrix(&frame);
        let view_matrix = camera.get_view_matrix();
        let hitpos = &hitres.block_pos;
        let transform_matrix = Matrix4f::id().translate(
            hitpos.get_x() as f32,
            hitpos.get_y() as f32,
            hitpos.get_z() as f32,
        );

        let parameters = DrawParameters {
            depth: self.pipeline.depth,
            backface_culling: self.pipeline.backface_culling,
            blend: Blend::alpha_blending(),
            ..Default::default()
        };
        let vertex_buffer = VertexBuffer::new(display, &self.verts).unwrap();
        let index_buffer =
            IndexBuffer::new(display, self.pipeline.primitive_type, &self.inds).unwrap();
        frame
            .draw(
                &vertex_buffer,
                &index_buffer,
                programs
                    .get_program(Identifier::new("position_color"))
                    .expect("failed to find the shader program"),
                &uniform! {
                    transform: transform_matrix.to_slice(),
                    perspective: perspective_matrix,
                    view: view_matrix,
                },
                &parameters,
            )
            .expect("failed to draw the frame");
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
    skybox_renderer: SkyBoxRenderer,

    select_box_renderer: SelectBoxRenderer,
}
impl WorldRenderer {
    pub fn new() -> Self {
        Self {
            time: 0.0,
            camera: Camera::default(),
            world_mesh: WorldMesh::new(),
            light_direction: Vector3f::new(-1.0, -1.0, -1.0).normalize(),
            chunk_buffers: HashMap::new(),
            skybox_renderer: SkyBoxRenderer::new(),
            select_box_renderer: SelectBoxRenderer::new(),
        }
    }
    pub fn render(
        &mut self,
        frame: &mut glium::Frame,
        display: &glium::Display<WindowSurface>,
        texture_manager: &TextureManager,
        programs: &ShaderRegistry,
        block_registry: &BlockRegistry,
        world: &mut World,
        player: &Player,
        render_settings: &RenderSettings,
    ) {
        self.time += 0.01;

        // 渲染天空盒
        self.skybox_renderer.render(
            frame,
            display,
            world,
            render_settings,
            programs,
            &self.camera,
        );
        // 渲染地形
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
            let chunk_buffer = self
                .chunk_buffers
                .entry(chunk.get_position())
                .or_insert_with(|| {
                    // 可能区块还没有上传
                    // 后面不用再上传了
                    chunk.clear_dirty();
                    let verts = chunk.get_verts();
                    let indices = chunk.get_indices();
                    ChunkBuffer::new(display, verts, indices)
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
                        .get_program(Identifier::new("position_color_tex_normal"))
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
        
        // 渲染选中方块高亮
        if player.hit_result.is_some() {
            let res = player.hit_result.as_ref().unwrap();
            self.select_box_renderer.render(
                frame,
                display,
                programs,
                &self.camera,
                world,
                player.hit_result.as_ref().unwrap(),
            );
        }
    }
}
