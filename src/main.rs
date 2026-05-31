#[macro_use]
extern crate glium;
pub mod noise;
pub mod player;
pub mod world;
pub mod entity;
pub mod tick;
#[macro_use]
pub mod mathutil;
pub mod utils;
pub mod mesh;
pub mod rendering;
pub mod resource;
pub mod registry;
use core::f32;
use std::{collections::BTreeMap, fmt::format, fs::OpenOptions, io::{self, Cursor, Read}, sync::{Arc, LazyLock, Mutex}, thread, time::{self, Instant}};
use mathutil::make_vec3;
use registry::{BlockRegistry, BlockTexture};
use resource::TextureManager;
use tick::Tickable;
use utils::{BlockPos, Direction, Identifier};
use glium::{IndexBuffer, Program, Surface, Texture2d, backend::glutin::SimpleWindowBuilder, glutin::surface::WindowSurface, index::NoIndices, texture::texture2d, uniforms::EmptyUniforms, winit::{application::ApplicationHandler, event::WindowEvent, event_loop::{self, ControlFlow, EventLoop, EventLoopBuilder}, keyboard::{Key, NamedKey}, window::Window}};
use image::{EncodableLayout, GenericImageView};
use world::{BlockState, CHUNK_HEIGHT, CHUNK_LENGTH, CHUNK_WIDTH};
use mesh::{Vertex, WorldMesh};
use rendering::{Camera, GameRenderer, WorldRenderer};

use crate::{entity::Transform, mathutil::{EulerAngle, Vector3f}, player::Player};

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
            player: Player::new(Vector3f::new(0.0, 15.0, 0.0),
            EulerAngle::by_axis(-f32::consts::PI/4.0, -f32::consts::PI/4.0, 0.0),0.1),
        }
    }

}
impl ApplicationHandler<AdditionalEvent> for MCMimickApp {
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
                self.game_renderer.update_camera(self.player.position.clone(), self.player.get_direction());
                // start drawing
                self.game_renderer.render(&self.texture_manager,&self.block_registry, &mut self.world,&self.player);
            },
            WindowEvent::KeyboardInput { 
                device_id, 
                event, 
                is_synthetic 
            }=>{
                match event.logical_key {
                    Key::Named(named_key)=>{
                        match named_key {
                            NamedKey::Escape=>{
                                event_loop.exit();
                            },
                            _=>{}
                        }
                    },
                    _=>{}
                }
                self.player.consume_keyevent(event);
            },
            WindowEvent::CursorMoved { device_id, position }=>{
                let center_x=self.window.inner_size().width as f32/2.0;
                let center_y=self.window.inner_size().height as f32/2.0;
                let delta_x=position.x as f32-center_x;
                let delta_y=position.y as f32-center_y;
                self.player.consume_mouse_move(delta_x, delta_y);
                // 将光标重新放回中心
                self.window.set_cursor_position(glium::winit::dpi::PhysicalPosition::new(center_x, center_y)).expect("failed to recenter the cursor");
            },
            _=>{},
        }
    }
    fn about_to_wait(&mut self, event_loop: &event_loop::ActiveEventLoop) {
        self.window.request_redraw();
    }
    fn user_event(&mut self, event_loop: &event_loop::ActiveEventLoop, event: AdditionalEvent) {
        // 现在直接当tick事件用
        self.player.tick();
        self.world.generate_chunks_around(self.player.position.clone());
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AdditionalEventType{
    Tick
}
#[derive(Clone, Debug)]
struct AdditionalEvent {
    event_type:AdditionalEventType
}
impl AdditionalEvent {
    pub fn new() -> Self {
	Self { event_type: AdditionalEventType::Tick  }
    }

}
fn main() {
    let event_loop = EventLoop::<AdditionalEvent>::with_user_event().build().expect("failed building the event loop");
    let event_loop_proxy=event_loop.create_proxy();
    let (window, display)=SimpleWindowBuilder::new().build(&event_loop);
    let mut app_handler = MCMimickApp::new(display, window);
    // registry
    app_handler.block_registry.register(Identifier::new("dirt"), BlockTexture::simple(Identifier::new("dirt"))).unwrap();
    app_handler.block_registry.register(Identifier::new("stone"), BlockTexture::simple(Identifier::new("stone"))).unwrap();
    
    let mut world=world::World::new();
    world.init_genereate();
    app_handler.world=world;

    
    // 计时线程
    let timer_thread=thread::spawn(move || {
	static last_time:LazyLock<Mutex<Instant>>=LazyLock::new(|| Mutex::new(Instant::now()));
	loop {	    
	    let now=time::Instant::now();
	    let mut last_time_lock=last_time.lock().unwrap();
	    let passed_time=now.duration_since(*last_time_lock);
	    // 10ms per tick
	    if passed_time.as_millis()>=10{
		event_loop_proxy.send_event(AdditionalEvent::new()).unwrap();
		*last_time_lock=now;
	    }
	}
    });
    let _ =event_loop.run_app(&mut app_handler);
    
    println!("Hello, world!");
}
