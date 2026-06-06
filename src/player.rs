use std::{
    collections::BTreeMap,
    ops::{Add, AddAssign},
};

use glium::winit::{
    event::KeyEvent,
    keyboard::{NamedKey, SmolStr},
};

use crate::{
    entity::{Collidable, CollidableEntity, CollisionBox, EntityLike, Transform, check_movable},
    mathutil::{EulerAngle, Normalizable, ScalarMultiplyDiv, Vector3f, VectorProduct},
    registry::BlockRegistry,
    tick::Tickable,
    utils::{BlockPos, Direction},
    world::World,
};

pub struct Player {
    pub position: Vector3f,
    // 绕轴旋转角度
    pub rotation: EulerAngle,
    pub velocity: Vector3f,

    pub speed: f32,

    aabb: CollisionBox,
    //
    moving: [bool; 6],
}
impl EntityLike for Player {}
impl CollidableEntity for Player {}
impl Collidable for Player {
    fn get_collision_box(&self) -> &crate::entity::CollisionBox {
        &self.aabb
    }
}
impl Tickable for Player {
    fn tick(&mut self, world: &mut World, block_registry: &BlockRegistry) {
        let forward = self
            .get_direction()
            .multiply_respectively(Vector3f::new(1.0, 0.0, 1.0))
            .normalize();
        let up = Vector3f::new(0.0, 1.0, 0.0);
        let right = forward.cross(&up);
        // 先计算出移动矢量
        let delta_x = self.moving[1] as i32 - self.moving[3] as i32 ;
        let delta_y = self.moving[4] as i32 - self.moving[5] as i32 ;
        let delta_z= self.moving[0] as i32 - self.moving[2] as i32 ;
        
        let mut move_vector=forward
                .multiply(delta_z as f32)
                .add(right.multiply(delta_x as f32))
                .add(up.multiply(delta_y as f32))
                .multiply(self.get_movement_speed());
        // 取出三个分量
        let movex=move_vector.multiply_respectively(Vector3f::new(1.0,0.0,0.0)).normalize().multiply(self.get_movement_speed());
        let movey=move_vector.multiply_respectively(Vector3f::new(0.0,1.0,0.0)).normalize().multiply(self.get_movement_speed());
        let movez=move_vector.multiply_respectively(Vector3f::new(0.0,0.0,1.0)).normalize().multiply(self.get_movement_speed());
        // 检查世界xyz方向的碰撞而不是玩家局部的xyz碰撞，这样才能实现贴墙滑动
        let zok = check_movable(
            self,
            &movez,
            world,
            block_registry,
        );
        let xok = check_movable(
            self,
            &movex,
            world,
            block_registry,
        );
        let yok = check_movable(
            self,
            &movey,
            world,
            block_registry,
        );
        if !xok {
            move_vector.set_x(0.0);
        }
        if !yok {
            move_vector.set_y(0.0);
        }
        if !zok {
            move_vector.set_z(0.0);
        }

        self.offset(
            move_vector
        );
        // println!("Player position: {:?}", self.position);
    }
}
impl Transform for Player {
    fn get_position(&self) -> Vector3f {
        self.position.clone()
    }

    fn set_position(&mut self, position: Vector3f) {
        self.position = position;
    }

    fn offset(&mut self, delta: Vector3f) {
        self.position.add_assign(delta);
    }

    fn get_velocity(&self) -> Vector3f {
        self.velocity.clone()
    }

    fn set_velocity(&mut self, velocity: Vector3f) {
        self.velocity = velocity;
    }

    fn add_velocity(&mut self, velocity: Vector3f) {
        self.velocity.add_assign(velocity);
    }

    fn get_rotation(&self) -> EulerAngle {
        self.rotation.clone()
    }

    fn set_rotation(&mut self, rotation: EulerAngle) {
        self.rotation = rotation;
    }

    fn rotate(&mut self, rotation: EulerAngle) {
        self.rotation.add_assign(rotation);
    }

    fn get_direction(&self) -> Vector3f {
        let yangle = self.rotation.get_y();
        let xangle = self.rotation.get_x();
        let x = xangle.cos() * yangle.sin();
        let y = xangle.sin();
        let z = yangle.cos() * xangle.cos();
        Vector3f::new(x, y, z)
    }

    fn get_movement_speed(&self) -> f32 {
        self.speed
    }

    fn set_movement_speed(&mut self, speed: f32) {
        self.speed = speed;
    }
}
impl Player {
    pub fn new(position: Vector3f, rotation: EulerAngle, speed: f32) -> Self {
        Self {
            position,
            rotation,
            speed,
            velocity: Vector3f::new(0.0, 0.0, 0.0),
            moving: [false; 6],
            aabb: CollisionBox {
                min: Vector3f::new(-0.5, -1.6, -0.5),
                max: Vector3f::new(0.5, 0.2, 0.5),
            },
        }
    }
    pub fn consume_keyevent(&mut self, event: KeyEvent) {
        let pressed = event.state.is_pressed();
        match event.logical_key {
            glium::winit::keyboard::Key::Named(named_key) => match named_key {
                NamedKey::Shift => {
                    self.moving[5] = pressed;
                }
                NamedKey::Space => {
                    self.moving[4] = pressed;
                }
                _ => {}
            },
            glium::winit::keyboard::Key::Character(character) => {
                let forward = self.get_direction();

                let kmap = BTreeMap::from([("w", 0i32), ("a", 1), ("s", 2), ("d", 3)]);
                let ch = kmap
                    .get(character.to_ascii_lowercase().as_str())
                    .unwrap_or(&-1);
                if *ch != -1 {
                    self.moving[*ch as usize] = pressed;
                }
            }
            glium::winit::keyboard::Key::Unidentified(native_key) => {}
            glium::winit::keyboard::Key::Dead(_) => {}
        }
    }
    pub fn consume_mouse_move(&mut self, delta_x: f32, delta_y: f32) {
        let sensitivity = 0.002;
        self.rotation = self
            .rotation
            .rotate(-delta_y * sensitivity, delta_x * sensitivity, 0.0);
        self.rotation.set_x(self.rotation.get_x().clamp(
            -std::f32::consts::FRAC_PI_2 + 0.01,
            std::f32::consts::FRAC_PI_2 - 0.01,
        ));
    }
}
