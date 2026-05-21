#[macro_use]
extern crate glium;
pub mod world;
pub mod mathutil;
use std::{collections::BTreeMap, fmt::format, fs::OpenOptions, io::{self, Cursor, Read}};

use glium::{IndexBuffer, Program, Surface, Texture2d, backend::glutin::SimpleWindowBuilder, glutin::{ surface::WindowSurface}, index::NoIndices, texture::texture2d, uniforms::EmptyUniforms, winit::{application::ApplicationHandler, event::WindowEvent, event_loop::{self, EventLoopBuilder}, window::Window}};
use image::{EncodableLayout, GenericImageView};

use crate::mathutil::{Vector3, Vector3f};
#[derive(Clone, Copy)]
struct Vertex{
    position: [f32; 3],
    color: [f32;4],
    uv: [f32;2],
}
impl Vertex {
    pub fn new(x:f32,y:f32,z:f32,color:[f32;4],uv:[f32;2]) -> Self {
        Self { position: [x, y, z], color, uv }
    }
}
implement_vertex!(Vertex, position, color, uv);
struct Camera{
    position: Vector3f,
    direction: Vector3f,
    up: Vector3f,
}
impl Camera {
    pub fn get_view_matrix(&self) -> [[f32; 4]; 4] {
        let position:[f32;3]=self.position.clone().into();
        let direction:[f32;3]=self.direction.clone().into();
        let up:[f32;3]=self.up.clone().into();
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
            position: Vector3f::new(0.0, 0.0, 0.0),
            direction: Vector3f::new(0.0, 0.0, -1.0),
            up: Vector3f::new(0.0, 1.0, 0.0),
        }
    }
}
struct MCMimickApp{
    display:glium::Display<WindowSurface>,
    window:Window,
    programs:BTreeMap<String, Program>,
    textures:BTreeMap<String, texture2d::Texture2d>,
    time:f32,
    // perspectives
    fov: f32,
    zfar:f32,
    znear:f32,
    // camera
    camera: Camera,
    // world
    world: world::World,
}
impl MCMimickApp {
    pub fn new(display: glium::Display<WindowSurface>, window: Window) -> Self {
        Self{
            display,
            window,
            programs: BTreeMap::new(),
            textures: BTreeMap::new(),
            time: 0.0,

            fov: 3.141592 / 3.0,
            zfar: 1024.0,
            znear: 0.1,

            camera: Camera::default(),
            world: world::World::new(),
        }
    }
    pub fn set_program(&mut self, name: &str, program: Program) {
        self.programs.insert(name.to_string(), program);
    }
    pub fn get_program(&self, name: &str) -> Option<&Program> {
        self.programs.get(name)
    }
    pub fn set_texture(&mut self, name: &str, texture: texture2d::Texture2d) {
        self.textures.insert(name.to_string(), texture);
    }
    pub fn get_texture(&self, name: &str) -> Option<&texture2d::Texture2d> {
        self.textures.get(name)
    }

    pub fn get_perspective_matrix(&self, frame: &glium::Frame) -> [[f32; 4]; 4] {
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

}
impl ApplicationHandler for MCMimickApp {
    fn resumed(&mut self, event_loop: &event_loop::ActiveEventLoop) {
        
    }

    fn window_event(
        &mut self,
        event_loop: &event_loop::ActiveEventLoop,
        window_id: glium::winit::window::WindowId,
        event: glium::winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested=>{
                event_loop.exit();
            },
            WindowEvent::RedrawRequested=>{

                let verts=vec![
                    Vertex::new(-0.5, -0.5, 0., [1., 0., 0., 1.], [0., 0.]),
                    Vertex::new(0.5, -0.5, 0., [0., 1., 0., 1.], [1., 0.]),
                    Vertex::new(0.5, 0.5, 0., [0., 0., 1., 1.], [1., 1.]),
                    Vertex::new(-0.5, 0.5, 0., [1., 1., 0., 1.], [0., 1.])
                ];
                self.time+=0.01;

                let transform_matrix=[
                    [1.,0.,0.,0.],
                    [0.,1.,0.,0.],
                    [0.,0.,1.,0.],
                    [0.,0.,1.0,1.0f32],
                ];
                let indices=vec![0u16, 1, 2, 0, 2, 3];
                let vertex_buffer=glium::VertexBuffer::new(&self.display, &verts).expect("failed creating vertex buffer");
                let index_buffer=IndexBuffer::new(&self.display, glium::index::PrimitiveType::TrianglesList,&indices).expect("failed to create index buffer");

                let mut frame=self.display.draw();
                let perspective_matrix=self.get_perspective_matrix(&frame);
                let view_matrix=self.camera.get_view_matrix();
                
                frame.clear_color(0., 0., 0., 1.);
                frame.draw(&vertex_buffer, &index_buffer, &self.get_program("program").expect("failed to find the shader program"), &uniform! {
                    transform: transform_matrix,
                    perspective: perspective_matrix,
                    view: view_matrix,
                    text: self.get_texture("dirt").expect("failed to find the texture")
                }, &Default::default()).expect("failed to draw the frame");
                frame.finish().expect("failed creating frame");
            }
            _=>{},
        }
    }
    fn about_to_wait(&mut self, event_loop: &event_loop::ActiveEventLoop) {
        self.window.request_redraw();
    }
}
pub fn load_into_texture2d(path:&str,display:&glium::Display<WindowSurface>)->Texture2d{
    let mut content_buffer=Vec::<u8>::new();
    OpenOptions::new().read(true).open(path).expect(&format!("failed to open texture file {}",path)).read_to_end(&mut content_buffer).expect(&format!("failed to read texture file {}",path));
    let image=image::load(Cursor::new(content_buffer), image::ImageFormat::Png).expect("failed to load the image").to_rgba8(); 
    let dimensions=image.dimensions();   
    let texture=texture2d::Texture2d::new(display, glium::texture::RawImage2d::from_raw_rgba_reversed(&image.into_raw(), dimensions)).expect("failed to load texture from image");
    texture
}
fn main() {
    let event_loop = EventLoopBuilder::new().build().expect("failed building the event loop");
    let (window, display)=SimpleWindowBuilder::new().build(&event_loop);
    let mut app_handler = MCMimickApp::new(display, window);
    // load shaders
    let vertex_shader_file=OpenOptions::new().read(true).open("vsh.glsl").expect("failed to open the vsh file");
    let fragment_shader_file=OpenOptions::new().read(true).open("fsh.glsl").expect("failed to open the fsh file");
    let vertex_shader_src=io::read_to_string(vertex_shader_file).expect("failed to read the vsh file");
    let fragment_shader_src=io::read_to_string(fragment_shader_file).expect("failed to read the fsh file");
    let program=Program::from_source(&app_handler.display, &vertex_shader_src, &fragment_shader_src, None).expect("failed creating the shader program");
    app_handler.set_program("program", program);

    let texture=load_into_texture2d("dirt.png", &app_handler.display);
    app_handler.set_texture("dirt", texture);

    app_handler.camera.position=Vector3f::new(0., 1., 0.0);
    app_handler.camera.direction=Vector3f::new(1., -1., 1.);

    let mut world=world::World::new();
    world.init_genereate();
    app_handler.world=world;
    let _ =event_loop.run_app(&mut app_handler);
    println!("Hello, world!");
}
