#[macro_use]
extern crate glium;
pub mod entity;
pub mod noise;
pub mod player;
pub mod tick;
pub mod world;
#[macro_use]
pub mod mathutil;
pub mod mesh;
pub mod registry;
pub mod rendering;
pub mod resource;
pub mod utils;
pub mod collision;
use core::f32;
use glium::{
    IndexBuffer, Program, Surface, Texture2d,
    backend::glutin::SimpleWindowBuilder,
    glutin::surface::WindowSurface,
    index::NoIndices,
    texture::texture2d,
    uniforms::EmptyUniforms,
    winit::{
        application::ApplicationHandler,
        event::WindowEvent,
        event_loop::{self, ControlFlow, EventLoop, EventLoopBuilder},
        keyboard::{Key, NamedKey},
        window::Window,
    },
};
use image::{EncodableLayout, GenericImageView};
use mesh::{Vertex, WorldMesh};
use registry::{BlockRegistry, BlockTexture};
use rendering::{Camera, GameRenderer, WorldRenderer};
use resource::TextureManager;
use std::{
    collections::BTreeMap,
    fmt::format,
    fs::OpenOptions,
    io::{self, Cursor, Read},
    sync::{Arc, LazyLock, Mutex},
    thread,
    time::{self, Instant},
};
use tick::Tickable;
use utils::{BlockPos, Direction, Identifier};
use world::{BlockState, CHUNK_HEIGHT, CHUNK_LENGTH, CHUNK_WIDTH};

use crate::{
    collision::{AABB, CollisionShape}, entity::Transform, mathutil::{EulerAngle, Vector2i, Vector3f}, player::Player, rendering::RenderSettings,
};

struct MCMimickApp {
    window: Window,
    game_running: bool,
    
    texture_manager: TextureManager,
    // world
    world: world::World,
    world_running:bool,
    // rendering
    game_renderer: GameRenderer,
    render_settings: RenderSettings,
    // registry
    block_registry: BlockRegistry,
    // player
    player: Player,
}
impl MCMimickApp {
    pub fn new(display: glium::Display<WindowSurface>, window: Window) -> Self {
        Self {
            window,
            texture_manager: TextureManager::new(&display),
            world: world::World::new(),
            game_renderer: GameRenderer::new(display),
            block_registry: BlockRegistry::new(),
            player: Player::new(
                Vector3f::new(0.0, 15.0, 0.0),
                EulerAngle::by_axis(-f32::consts::PI / 4.0, -f32::consts::PI / 4.0, 0.0),
                0.1,
            ),
            render_settings: RenderSettings::new(2),
            world_running: false,
            game_running: true,
        }
    }
}
impl ApplicationHandler<AdditionalEvent> for MCMimickApp {
    fn resumed(&mut self, event_loop: &event_loop::ActiveEventLoop) {}

    fn window_event(
        &mut self,
        event_loop: &event_loop::ActiveEventLoop,
        window_id: glium::winit::window::WindowId,
        event: glium::winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.game_renderer
                    .update_camera(self.player.position.clone(), self.player.get_direction());
                // start drawing
                self.game_renderer.render(
                    &self.texture_manager,
                    &self.block_registry,
                    &mut self.world,
                    &self.player,
                    &self.render_settings
                );
            }
            WindowEvent::KeyboardInput {
                device_id,
                event,
                is_synthetic,
            } => {
                match event.logical_key {
                    Key::Named(named_key) => match named_key {
                        NamedKey::Escape => {
                            event_loop.exit();
                        }
                        _ => {}
                    },
                    _ => {}
                }
                self.player.consume_keyevent(event);
            }
            WindowEvent::CursorMoved {
                device_id,
                position,
            } => {
                let center_x = self.window.inner_size().width as f32 / 2.0;
                let center_y = self.window.inner_size().height as f32 / 2.0;
                let delta_x = position.x as f32 - center_x;
                let delta_y = position.y as f32 - center_y;
                self.player.consume_mouse_move(delta_x, delta_y);
                // 将光标重新放回中心
                self.window
                    .set_cursor_position(glium::winit::dpi::PhysicalPosition::new(
                        center_x, center_y,
                    ))
                    .expect("failed to recenter the cursor");
            },
            WindowEvent::MouseInput { device_id, state, button }=>{
                if state.is_pressed() {
                    self.player.consume_mouse_button(button, &mut self.world);
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &event_loop::ActiveEventLoop) {
        self.window.request_redraw();
    }
    fn user_event(&mut self, event_loop: &event_loop::ActiveEventLoop, event: AdditionalEvent) {
        // 现在直接当tick事件用
        self.player.tick(&self.world);
        self.world.generate_around(Vector2i::new(self.player.get_position().get_x() as i32/CHUNK_WIDTH, self.player.get_position().get_z() as i32/CHUNK_LENGTH), 8);
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AdditionalEventType {
    Tick,
}
#[derive(Clone, Debug)]
struct AdditionalEvent {
    event_type: AdditionalEventType,
}
impl AdditionalEvent {
    pub fn new() -> Self {
        Self {
            event_type: AdditionalEventType::Tick,
        }
    }
}
fn main() {
    let event_loop = EventLoop::<AdditionalEvent>::with_user_event()
        .build()
        .expect("failed building the event loop");
    let event_loop_proxy = event_loop.create_proxy();
    let (window, display) = SimpleWindowBuilder::new().build(&event_loop);
    let mut app_handler = MCMimickApp::new(display, window);
    // registry
    app_handler
        .block_registry
        .register(
            Identifier::new("dirt"),
            BlockTexture::simple(Identifier::new("dirt")),
            CollisionShape::single(AABB::new(Vector3f::new(0.0, 0.0, 0.0), Vector3f::new(1.0, 1.0, 1.0)))
        )
        .unwrap();
    app_handler
        .block_registry
        .register(
            Identifier::new("stone"),
            BlockTexture::simple(Identifier::new("stone")),
            CollisionShape::single(AABB::new(Vector3f::new(0.0, 0.0, 0.0), Vector3f::new(1.0, 1.0, 1.0)))
        )
        .unwrap();
    app_handler
        .block_registry
        .register(
            Identifier::new("grass_block"),
            BlockTexture::pillar(Identifier::new("grass_block_top"),Identifier::new("dirt"),Identifier::new("grass_block_side")),
            CollisionShape::single(AABB::new(Vector3f::new(0.0, 0.0, 0.0), Vector3f::new(1.0, 1.0, 1.0)))
        )
        .unwrap();
    // render settings
    app_handler.render_settings.vision_distance=4;
    let mut world = world::World::new();
    world.generate_around(Vector2i::new(0, 0), 5);
    app_handler.world = world;

    // 计时线程
    let timer_thread = thread::spawn(move || {
        static last_time: LazyLock<Mutex<Instant>> = LazyLock::new(|| Mutex::new(Instant::now()));
        while app_handler.game_running {
            let now = time::Instant::now();
            let mut last_time_lock = last_time.lock().unwrap();
            let passed_time = now.duration_since(*last_time_lock);
            // 10ms per tick
            if passed_time.as_millis() >= 10 {
                let _=event_loop_proxy.send_event(AdditionalEvent::new());
                *last_time_lock = now;
            }
        }
    });

    app_handler.world_running=true;
    let _ = event_loop.run_app(&mut app_handler);
    app_handler.game_running=false;
    println!("Hello, world!");
}
