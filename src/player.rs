use std::ops::{Add, AddAssign};

use glium::winit::{event::KeyEvent, keyboard::{NamedKey, SmolStr}};

use crate::mathutil::{EulerAngle, ScalarMultiplyDiv, Vector3f};

pub struct Player{
    pub position:Vector3f,
    // 绕轴旋转角度
    pub rotation:EulerAngle,

    pub speed:f32
}
impl Default for Player {
    fn default() -> Self {
        Self { position: Vector3f::new(0.0, 0.0, 0.0), rotation: EulerAngle::new(0.0, 0.0, 0.0), speed: 1.0 }
    }
}
impl Player {
    pub fn new(position:Vector3f, rotation:EulerAngle, speed:f32) -> Self {
        Self { position, rotation, speed }
    }
    pub fn get_forward_vector(&self)->Vector3f{
        let yaw = self.rotation.get_y();
        let pitch = self.rotation.get_x();
        let x = yaw.cos() * pitch.cos();
        let y = pitch.sin();
        let z = yaw.sin() * pitch.cos();
        Vector3f::new(x, y, z)
    }

    pub fn offset(&mut self,delta:Vector3f){
        self.position += delta;
    }
    pub fn rotate(&mut self, delta:EulerAngle){
        self.rotation += delta;
    }
    pub fn consume_keyevent(&mut self, event:KeyEvent){
        match event.logical_key {
            glium::winit::keyboard::Key::Named(named_key) => {
                match named_key {
                    NamedKey::Shift=>{
                        self.offset(Vector3f::new(0., -self.speed, 0.));
                    },
                    NamedKey::Space=>{
                        self.offset(Vector3f::new(0., self.speed, 0.));
                    }
                    _=>{}
                }
            },
            glium::winit::keyboard::Key::Character(character) => {
                let forward=self.get_forward_vector();
                match character.as_str() {
                    "w"=>{
                        self.offset(forward.multiply(self.speed));
                    },
                    "a"=>{
                        self.offset(forward.cross(&(Vector3f::new(0.,1.,0.).multiply(self.speed))));
                    },
                    "s"=>{
                        self.offset(forward.multiply(-self.speed));
                    },
                    "d"=>{
                        self.offset(forward.cross(&Vector3f::new(0.,1.,0.).multiply(-self.speed)));
                    }
                    _=>{}
                    
                }
            },
            glium::winit::keyboard::Key::Unidentified(native_key) => {},
            glium::winit::keyboard::Key::Dead(_) => {},
        }
    }
    pub fn rotation_to_direction(&self)->Vector3f{
        let (yaw, pitch) = (self.rotation.get_y(), self.rotation.get_x());
        let x = yaw.cos() * pitch.cos();
        let y = pitch.sin();
        let z = yaw.sin() * pitch.cos();
        Vector3f::new(x, y, z)
    }
}
