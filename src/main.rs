#[macro_use]
extern crate glium;
pub mod player;
pub mod world;
#[macro_use]
pub mod mathutil;
pub mod utils;
pub mod mesh;
pub mod rendering;
pub mod resource;
pub mod registry;
use core::f32;
use std::{collections::BTreeMap, fmt::format, fs::OpenOptions, io::{self, Cursor, Read}};
use mathutil::make_vec3;
use registry::{BlockRegistry, BlockTexture};
use resource::TextureManager;
use utils::{BlockPos, Direction, Identifier};
use glium::{IndexBuffer, Program, Surface, Texture2d, backend::glutin::SimpleWindowBuilder, glutin::{ surface::WindowSurface}, index::NoIndices, texture::texture2d, uniforms::EmptyUniforms, winit::{application::ApplicationHandler, event::WindowEvent, event_loop::{self, EventLoopBuilder}, window::Window}};
use image::{EncodableLayout, GenericImageView};
use world::{BlockState, CHUNK_HEIGHT, CHUNK_LENGTH, CHUNK_WIDTH};
use mesh::{Vertex, WorldMesh};
use rendering::{Camera, GameRenderer, WorldRenderer};
use crate::{mathutil::{EulerAngle, Vector3f}, player::Player};

struct MCMimickApp{
    window:Window,
    
    texture_manager:TextureManager,
    // world
    world: world::World,
    // rendering
    game_renderer:GameRenderer,
    // registry
    block_registry:BlockRegistry,
    // player 
    player:Player
}
impl MCMimickApp {
    pub fn new(display: glium::Display<WindowSurface>, window: Window) -> Self {
        Self{
            window,
            texture_manager:TextureManager::new(&display),
            world: world::World::new(),
	    game_renderer:GameRenderer::new(display),
            block_registry: BlockRegistry::new(),
            player: Player::new(Vector3f::new(0.0, 4.0, 0.0),
            EulerAngle::by_axis(-f32::consts::PI/4.0, -f32::consts::PI/4.0, 0.0),0.1),
        }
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
                self.game_renderer.update_camera(self.player.position.clone(), self.player.rotation_to_direction());
                // start drawing
                self.game_renderer.render(&self.texture_manager,&self.block_registry, &mut self.world);
            },
            WindowEvent::KeyboardInput { 
                device_id, 
                event, 
                is_synthetic 
            }=>{
                self.player.consume_keyevent(event);
            }
            _=>{},
        }
    }
    fn about_to_wait(&mut self, event_loop: &event_loop::ActiveEventLoop) {
        self.window.request_redraw();
    }
}
fn main() {
    let event_loop = EventLoopBuilder::new().build().expect("failed building the event loop");
    let (window, display)=SimpleWindowBuilder::new().build(&event_loop);
    let mut app_handler = MCMimickApp::new(display, window);
    // registry
    app_handler.block_registry.register(Identifier::new("dirt"), BlockTexture::simple(Identifier::new("dirt"))).unwrap();
    app_handler.block_registry.register(Identifier::new("stone"), BlockTexture::simple(Identifier::new("stone"))).unwrap();
    
    let mut world=world::World::new();
    world.init_genereate();
    app_handler.world=world;
    let _ =event_loop.run_app(&mut app_handler);
    println!("Hello, world!");
}
