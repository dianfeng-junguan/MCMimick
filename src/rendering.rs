use std::{collections::BTreeMap, fs::OpenOptions, io};

use glium::{Frame, IndexBuffer, Program, Surface, glutin::{display::Display, surface::WindowSurface}, texture::texture2d};

use crate::{MCMimickApp, mathutil::{Vector3f, make_vec3}, mesh::{Vertex, WorldMesh}, resource::TextureManager, world::{self, World}};

pub struct Camera{
    
    // perspectives
    pub fov: f32,
    pub zfar:f32,
    pub znear:f32,
    pub position: Vector3f,
    pub direction: Vector3f,
    pub up: Vector3f,
}
impl Camera {
    
    pub fn get_perspective_matrix(&self, frame: &Frame) -> [[f32; 4]; 4] {
        let perspective = {
            let (width, height) = frame.get_dimensions();
            let aspect_ratio = height as f32 / width as f32;

            let fov: f32 = self.fov;
            let zfar = self.zfar;
            let znear = self.znear;

            let f = 1.0 / (fov / 2.0).tan();

            [
                [f *   aspect_ratio   ,    0.0,              0.0              ,   0.0],
                [         0.0         ,     f ,              0.0              ,   0.0],
                [         0.0         ,    0.0,  (zfar+znear)/(zfar-znear)    ,   1.0],
                [         0.0         ,    0.0, -(2.0*zfar*znear)/(zfar-znear),   0.0],
            ]
        };
        perspective
    }

    pub fn get_view_matrix(&self) -> [[f32; 4]; 4] {
        let position=self.position.as_slice().unwrap();
        let direction=self.direction.as_slice().unwrap();
        let up=self.up.as_slice().unwrap();
        let f = {
            let f = direction;
            let len = f[0] * f[0] + f[1] * f[1] + f[2] * f[2];
            let len = len.sqrt();
            [f[0] / len, f[1] / len, f[2] / len]
        };

        let s = [up[1] * f[2] - up[2] * f[1],
                up[2] * f[0] - up[0] * f[2],
                up[0] * f[1] - up[1] * f[0]];

        let s_norm = {
            let len = s[0] * s[0] + s[1] * s[1] + s[2] * s[2];
            let len = len.sqrt();
            [s[0] / len, s[1] / len, s[2] / len]
        };

        let u = [f[1] * s_norm[2] - f[2] * s_norm[1],
                f[2] * s_norm[0] - f[0] * s_norm[2],
                f[0] * s_norm[1] - f[1] * s_norm[0]];

        let p = [-position[0] * s_norm[0] - position[1] * s_norm[1] - position[2] * s_norm[2],
                -position[0] * u[0] - position[1] * u[1] - position[2] * u[2],
                -position[0] * f[0] - position[1] * f[1] - position[2] * f[2]];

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
	    
            position: make_vec3(0.0, 1.0, 0.0),
            direction: make_vec3(1.0, -1.0, 1.0),
            up: make_vec3(0.0, 1.0, 0.0),
        }
	
    }
}
/// GameRenderer 负责游戏中全局的渲染管理。它包含:
/// WorldRenderer: 世界内容的绘制，方块，实体等。
/// GUIRenderer: gui的绘制
pub struct GameRenderer{
    programs:BTreeMap<String, Program>,
    world_renderer:WorldRenderer,

    pub display:glium::Display<WindowSurface>,

}
impl GameRenderer {
    pub fn new(display:glium::Display<WindowSurface>) -> Self {
	let mut gr=Self {
	    programs: BTreeMap::new(),
	    world_renderer: WorldRenderer::new(),
	    display: display
	};
	    // load shaders
	let vertex_shader_file=OpenOptions::new().read(true).open("vsh.glsl").expect("failed to open the vsh file");
	let fragment_shader_file=OpenOptions::new().read(true).open("fsh.glsl").expect("failed to open the fsh file");
	let vertex_shader_src=io::read_to_string(vertex_shader_file).expect("failed to read the vsh file");
	let fragment_shader_src=io::read_to_string(fragment_shader_file).expect("failed to read the fsh file");
	let program=Program::from_source(&gr.display, &vertex_shader_src, &fragment_shader_src, None).expect("failed creating the shader program");
	gr.set_program("program", program);


	gr
    }
    pub fn set_program(&mut self, name: &str, program: Program) {
        self.programs.insert(name.to_string(), program);
    }
    pub fn get_program(&self, name: &str) -> Option<&Program> {
        self.programs.get(name)
    }
    pub fn render(&mut self,texture_manager:&TextureManager,world:&mut World){
	let mut frame = self.display.draw();
	frame.clear_color(0., 0., 0., 1.);
	// 世界渲染部分
	self.world_renderer.render(&mut frame,&mut self.display, texture_manager,&self.programs,world);
	frame.finish().expect("failed creating frame");
    }
}
/// WorldRenderer 用于绘制世界中的物体
pub struct WorldRenderer {
    time:f32,
    // camera
    camera: Camera,
    // mesh
    world_mesh:WorldMesh,

}
impl WorldRenderer {
    pub fn new() -> Self {
	Self { time: 0.0, camera: Camera::default(), world_mesh: WorldMesh::new()  }
    }
    pub fn render(&mut self,frame:&mut glium::Frame,display:&glium::Display<WindowSurface>,
		  texture_manager:&TextureManager,programs:&BTreeMap<String,Program>,world:&mut World){
	self.time+=0.01;
	let (verts,indices)=self.world_mesh.build_mesh(world);
	let vertex_buffer=glium::VertexBuffer::new(display, &verts).expect("failed creating vertex buffer");
        let index_buffer=IndexBuffer::new(display, glium::index::PrimitiveType::TrianglesList,&indices).expect("failed to create index buffer");
	let transform_matrix=[
            [1.,0.,0.,0.],
            [0.,1.,0.,0.],
            [0.,0.,1.,0.],
            [0.,0.,1.0,1.0f32],
        ];

        let perspective_matrix=self.camera.get_perspective_matrix(&frame);
        let view_matrix=self.camera.get_view_matrix();
        
        
        frame.draw(&vertex_buffer, &index_buffer, programs.get("program").expect("failed to find the shader program"), &uniform! {
            transform: transform_matrix,
            perspective: perspective_matrix,
            view: view_matrix,
            text: texture_manager.get_texture("dirt").expect("failed to find the texture")
        }, &Default::default()).expect("failed to draw the frame");
        
    }
}
