use core::panic;
use std::{collections::BTreeMap, ops::{Add, AddAssign}, println};

use glium::winit::{event::{KeyEvent, MouseButton}, keyboard::{NamedKey, SmolStr}};

use crate::{collision::{AABB, CollisionShape}, entity::{Gravity, Transform}, mathutil::{EulerAngle, Normalizable, Raycast, ScalarMultiplyDiv, Vector3f, Vector3i, VectorBetweenSlice, VectorProduct}, tick::Tickable, utils::Direction, world::{BlockState, World}};
pub struct RaycastHitResult{
    // 碰到的方块的接触位置
    pub position:Vector3f,
    // 碰到的方块位置
    pub block_pos:Vector3i
}
pub struct Player{
    pub position:Vector3f,
    // 绕轴旋转角度
    pub rotation:EulerAngle,
    pub velocity:Vector3f,

    pub speed:f32,
    collision_shape:CollisionShape,
    //
    moving:[bool;6],
    on_ground:bool,

    pub hit_result:Option<RaycastHitResult>
}
impl Gravity for Player {
    fn get_gravity(&self)->f32 {
        return 48e-4;
    }

    fn is_on_ground(&self,world:&World)->bool {
        return self.on_ground;
    }
}
impl Tickable for Player {
    fn tick(&mut self, world:&World) {
        let forward=self.get_direction().multiply_respectively(Vector3f::new(1.0, 0.0, 1.0)).normalize();
        let up=Vector3f::new(0.0, 1.0, 0.0);
        let right=forward.cross(&up);
        // 计算射线
        let ray = Raycast{
            start: self.get_position(),
            direction: self.get_direction(),
            max_distance: 6.0,
        };
        if let Some(hitres) = world.calc_raycast(&ray){
            self.hit_result = Some(hitres);
        }else {
            self.hit_result = None;
        }
        // 添加重力
        if self.is_on_ground(world) {
            let v = self.get_velocity();
            self.set_velocity(Vector3f::new(v.get_x(), 0.0, v.get_z()));
        }
        if self.moving[4] && self.is_on_ground(world) {
            self.add_velocity(up.multiply(0.12));
        }
        self.add_velocity(Vector3f::new(0.0, -self.get_gravity(), 0.0));

        let mut final_speed_vector=forward
                .multiply((self.moving[0] as i32-self.moving[2] as i32) as f32)
                .add(right.multiply((self.moving[1] as i32-self.moving[3] as i32) as f32))
                // .add(up.multiply((self.moving[4] as i32-self.moving[5] as i32) as f32))
                .multiply(self.get_movement_speed())+self.get_velocity();
        
        // 检查碰撞
        // 分轴检测
        let mut player_pos = self.get_position();
        let step= 1.0f32;
        fn correct_axis(axis:i32, world: &World, final_speed_vector: &mut Vector3f, player_pos: &mut Vector3f, collision_shape:&CollisionShape, step: f32, aabb_bias: Vector3f)->bool{
            // x
            let mut blocked_flag=false;
            let check_part = match axis {
                0=>final_speed_vector.get_x(),
                1=>final_speed_vector.get_y(),
                2=>final_speed_vector.get_z(),
                _=>panic!("wrong direction")
            };
            let considering_aabb = 
                if check_part>0.0 {
                    match axis {
                        0=>collision_shape.get_max_x(),
                        1=>collision_shape.get_max_y(),
                        2=>collision_shape.get_max_z(),
                        _=>panic!("wrong direction")
                    }
                } else {
                    match axis {
                        0=>collision_shape.get_min_x(),
                        1=>collision_shape.get_min_y(),
                        2=>collision_shape.get_min_z(),
                        _=>panic!("wrong direction")
                    }
                };
            for ix in 0..(check_part.abs()/step).ceil() as i32 {
                // 根据运动方向加偏移到碰撞箱的“前沿”，而不是按照玩家中心点计算
                let step_len = (step*(ix+1) as f32).min(check_part.abs())*check_part.signum();
                let try_pos = player_pos.clone() + 
                match axis {
                    // aabb_bias 用来移动到碰撞箱前沿平面指定点处
                    0=>Vector3f::new(considering_aabb, aabb_bias.get_y(), aabb_bias.get_z()),
                    1=>Vector3f::new(aabb_bias.get_x(), considering_aabb,  aabb_bias.get_z()),
                    2=>Vector3f::new(aabb_bias.get_x(), aabb_bias.get_y(), considering_aabb),
                    _=>panic!("wrong direction")
                } + 
                match axis {
                    0=>Vector3f::new(step_len, 0.0, 0.0),
                    1=>Vector3f::new(0.0, step_len,  0.0),
                    2=>Vector3f::new(0.0, 0.0, step_len),
                    _=>panic!("wrong direction")
                };
                fn get_block_coord(pos: f32, bias: f32) -> f32 {
                    if bias > 0.0 {
                        pos.ceil() - 1.0
                    } else {
                        pos.floor()
                    }
                }
                // 按照运动方向获取“前方”的方块
                let dest_blockpos = Vector3f::new(
                    if axis == 0 {
                        try_pos.get_x().floor()
                    } else {
                        get_block_coord(try_pos.get_x(), aabb_bias.get_x())
                    },

                    if axis == 1 {
                        try_pos.get_y().floor()
                    } else {
                        get_block_coord(try_pos.get_y(), aabb_bias.get_y())
                    },

                    if axis == 2 {
                        try_pos.get_z().floor()
                    } else {
                        get_block_coord(try_pos.get_z(), aabb_bias.get_z())
                    },
                );
                if let Some(blk) = world.get_block(dest_blockpos.get_x() as i32,dest_blockpos.get_y() as i32,dest_blockpos.get_z() as i32) {
                    if blk!=BlockState::AIR {
                        // 有方块阻挡
                        // 减去重叠部分进行修正
                        blocked_flag=true;
                        let dstblk_pos = if check_part>0.0 {
                            // 正方向
                            match axis {
                                0=>dest_blockpos.get_x(),
                                1=>dest_blockpos.get_y(),
                                2=>dest_blockpos.get_z(),
                                _=>panic!("wrong direction")
                            }
                        }else{
                            // 反方向，取方块的另一边
                            match axis {
                                0=>dest_blockpos.get_x()+1.0,
                                1=>dest_blockpos.get_y()+1.0,
                                2=>dest_blockpos.get_z()+1.0,
                                _=>panic!("wrong direction")
                            }
                        };
                        let player_pos_part = match axis {
                            0=>player_pos.get_x(),
                            1=>player_pos.get_y(),
                            2=>player_pos.get_z(),
                            _=>panic!("wrong direction")
                        };
                        let dis = {
                            let mut dis = dstblk_pos - player_pos_part - considering_aabb;
                            // 漂移误差
                            if dis.abs() < 1e-6 {
                                dis=0.0;
                            }
                            if check_part > 0.0 {
                                dis.clamp(0.0, check_part)
                            } else {
                                dis.clamp(check_part, 0.0)
                            }
                        };
                        match axis {
                            0=>final_speed_vector.set_x(dis),
                            1=>final_speed_vector.set_y(dis),
                            2=>final_speed_vector.set_z(dis),
                            _=>panic!("wrong direction")
                        };
                        break;
                    }
                }
            }
            return blocked_flag;
        }
        let aabb = self.collision_shape.boxes.get(0).unwrap();
        let maxv= &aabb.max;
        let minv= &aabb.min;
        let dir_vectors = vec![Vector3f::new(0.0,1.0,1.0),Vector3f::new(1.0,0.0,1.0),Vector3f::new(1.0,1.0,0.0)];
        macro_rules! coraxis {
            ($dir:literal,$x:ident,$y:ident,$z:ident) => {
                correct_axis($dir, world, &mut final_speed_vector, &mut player_pos, &self.collision_shape, step, Vector3f::new($x.get_x(),$y.get_y(),$z.get_z()))
            };
        }
        // 检测四个角
        coraxis!(0,minv,minv,minv);
        coraxis!(0,minv,minv,maxv);
        coraxis!(0,minv,maxv,minv);
        coraxis!(0,minv,maxv,maxv);
        // 模拟移动修正后的距离，用于后面轴的计算
        player_pos=player_pos.add(Vector3f::new(final_speed_vector.get_x(), 0.0, 0.0));
        
        let falling = final_speed_vector.get_y()<0.0;
        let y_blocked_flag = coraxis!(1,minv,minv,minv)||
        coraxis!(1,minv,minv,maxv)||
        coraxis!(1,maxv,minv,minv)||
        coraxis!(1,maxv,minv,maxv);
        // 判断是否在地上
        self.on_ground = if y_blocked_flag && falling { true } else { false };
        player_pos=player_pos.add(Vector3f::new(0.0, final_speed_vector.get_y(), 0.0));
        
        coraxis!(2,minv,minv,minv);
        coraxis!(2,minv,maxv,minv);
        coraxis!(2,maxv,minv,minv);
        coraxis!(2,maxv,maxv,minv);
        player_pos=player_pos.add(Vector3f::new(0.0, 0.0, final_speed_vector.get_z()));


        self.offset(final_speed_vector);
        // println!("Player position: {:?}", self.position);
    }
}
impl Transform for Player {
    fn get_position(&self)->Vector3f {
        self.position.clone()
    }

    fn set_position(&mut self, position:Vector3f) {
        self.position=position;
    }

    fn offset(&mut self, delta:Vector3f) {
        self.position.add_assign(delta);
    }

    fn get_velocity(&self)->Vector3f {
        self.velocity.clone()
    }

    fn set_velocity(&mut self, velocity:Vector3f) {
        self.velocity=velocity;
    }

    fn add_velocity(&mut self, velocity:Vector3f) {
        self.velocity.add_assign(velocity);
    }

    fn get_rotation(&self)->EulerAngle {
        self.rotation.clone()
    }

    fn set_rotation(&mut self, rotation:EulerAngle) {
        self.rotation=rotation;
    }

    fn rotate(&mut self, rotation:EulerAngle) {
        self.rotation.add_assign(rotation);
    }

    fn get_direction(&self)->Vector3f {
        let yangle = self.rotation.get_y();
        let xangle = self.rotation.get_x();
        let x = xangle.cos()*yangle.sin();
        let y = xangle.sin();
        let z = yangle.cos()*xangle.cos();
        Vector3f::new(x, y, z)
    }

    fn get_movement_speed(&self)->f32 {
        self.speed
    }

    fn set_movement_speed(&mut self, speed:f32) {
        self.speed=speed;
    }
}
impl Player {
    pub fn new(position:Vector3f, rotation:EulerAngle, speed:f32) -> Self {
        Self { position, rotation, speed, velocity: Vector3f::new(0.0, 0.0, 0.0), moving: [false;6], collision_shape: CollisionShape::single(AABB::new(
                Vector3f::new(-0.4, -1.6, -0.4),
                Vector3f::new(0.4, 0.2, 0.4))),
            on_ground: false,
            hit_result: None
        }
    }
    pub fn get_eye_position(&self)->Vector3f{
        return self.get_position()+Vector3f::new(0.4,1.6,0.4);
    }
    pub fn consume_mouse_button(&mut self, button:MouseButton, world:&mut World){
        match button {
            MouseButton::Left=>{
                // destroy 
                if let Some(hitres) = self.hit_result.as_ref() {
                    let pos = hitres.block_pos.clone();
                    world.set_block(pos.get_x(), pos.get_y(), pos.get_z(), BlockState::AIR);
                }
            },
            MouseButton::Right=>{
                // build 
                if let Some(hitres) = self.hit_result.as_ref() {
                    let pos = hitres.block_pos.clone();
                    let blockcenter = Vector3f::new(pos.get_x() as f32+0.5, pos.get_y() as f32+0.5, pos.get_z() as f32+0.5);
                    let touchpos= hitres.position.clone();
                    // 寻找看向的那一面
                    let delta = (touchpos - blockcenter).normalize();
                    let vector = delta.to_slice();
                    let mut max_dir = 0;
                    let mut max_direction = if vector[0] > 0.0 { 1i32 } else { -1i32 };
                    let dirs = [ 1, -1, 2, -2, 3, -3];
                    for i in 0..3 {
                        if vector[max_dir].abs() < vector[i].abs() {
                            max_dir = i;
                            max_direction = if vector[i] > 0.0 {dirs[i*2]} else {dirs[i*2+1]};
                        }
                    }
                    let mut offset= [0,0,0];
                    offset[max_direction.abs() as usize-1]=max_direction.signum();
                    let placepos = pos + Vector3i::from_slice(offset);

                    world.set_block(placepos.get_x(), placepos.get_y(), placepos.get_z(), BlockState::STONE);
                }
            },
            _=>{}
        }
    }
    pub fn consume_keyevent(&mut self, event:KeyEvent){
	let pressed=event.state.is_pressed();
        match event.logical_key {
            glium::winit::keyboard::Key::Named(named_key) => {
                match named_key {
                    NamedKey::Shift=>{
                        self.moving[5]=pressed;
                    },
                    NamedKey::Space=>{
                        self.moving[4]=pressed;
                    }
                    _=>{}
                }
            },
            glium::winit::keyboard::Key::Character(character) => {
                let forward=self.get_direction();
		
		let kmap=BTreeMap::from([
		    ("w",0i32),
		    ("a",1),
		    ("s",2),
		    ("d",3)
		]);
		let ch=kmap.get(character.to_ascii_lowercase().as_str()).unwrap_or(&-1);
		if *ch!=-1 {
		    self.moving[*ch as usize]=pressed;
		}
		
                
            },
            glium::winit::keyboard::Key::Unidentified(native_key) => {},
            glium::winit::keyboard::Key::Dead(_) => {},
        }
    }
    pub fn consume_mouse_move(&mut self, delta_x:f32, delta_y:f32){
        let sensitivity=0.002;
        self.rotation=self.rotation.rotate(-delta_y*sensitivity, delta_x*sensitivity, 0.0);
        self.rotation.set_x(self.rotation.get_x().clamp(-std::f32::consts::FRAC_PI_2+0.01, std::f32::consts::FRAC_PI_2-0.01));
    }
}
