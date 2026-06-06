use crate::{mathutil::{EulerAngle, Vector3f, within}, registry::BlockRegistry, world::World};

pub trait Transform {
    fn get_position(&self)->Vector3f;
    fn set_position(&mut self, position:Vector3f);
    fn offset(&mut self, delta:Vector3f);

    fn get_velocity(&self)->Vector3f;
    fn set_velocity(&mut self, velocity:Vector3f);
    fn add_velocity(&mut self, velocity:Vector3f);

    fn get_rotation(&self)->EulerAngle;
    fn set_rotation(&mut self, rotation:EulerAngle);
    fn rotate(&mut self, rotation:EulerAngle);
    fn get_direction(&self)->Vector3f;

    /// get the speed of voluntary movement
    fn get_movement_speed(&self)->f32;
    fn set_movement_speed(&mut self, speed:f32);
    
}
pub trait Collidable {
    fn get_collision_box(&self)->&CollisionBox;
}
pub trait EntityLike:Transform {
    
}
pub trait CollidableEntity:EntityLike+Collidable {
    
}
#[derive(Clone)]
pub struct CollisionBox{
    pub min:Vector3f,
    pub max:Vector3f
}
impl CollisionBox {
    pub fn new(min:Vector3f,max:Vector3f) -> Self {
        Self { min, max }
    }
    /// 是否相交
    pub fn intersects(&self, another:&CollisionBox)->bool {
        within(self.min.get_x(), another.min.get_x(), another.max.get_x(), false)&&
        within(self.min.get_y(), another.min.get_y(), another.max.get_y(), false)&&
        within(self.min.get_z(), another.min.get_z(), another.max.get_z(), false)||
        within(self.max.get_x(), another.min.get_x(), another.max.get_x(), false)&&
        within(self.max.get_y(), another.min.get_y(), another.max.get_y(), false)&&
        within(self.max.get_z(), another.min.get_z(), another.max.get_z(), false)
    }
}

/// 检查能否在这个方向移动，考虑到可能碰到方块
/// direction 的模长是有含义的，代表了移动这么长距离是否是可以的
pub fn check_movable(
    entity: &dyn CollidableEntity,
    direction: &Vector3f,
    world: &World,
    block_registry: &BlockRegistry,
) -> bool {
    let position_tried = entity.get_position().add(direction.clone());
    let aabb = {
        let mut v = entity.get_collision_box().clone();
        v.min+=position_tried.clone();
        v.max+=position_tried;
        v
    };
    let min = aabb.min.clone();
    let max = aabb.max.clone();
    let min = BlockPos::new(
        min.get_x().floor() as i32,
        min.get_y().floor() as i32,
        min.get_z().floor() as i32,
    );
    let max = BlockPos::new(
        max.get_x().floor() as i32,
        max.get_y().floor() as i32,
        max.get_z().floor() as i32,
    );
    for x in min.get_x()..=max.get_x() {
        for y in min.get_y()..=max.get_y() {
            for z in min.get_z()..=max.get_z() {
                if let Some(b) = world.get_block(x, y, z) {
                    let block_aabb = CollisionBox::new(
                        Vector3f::new(x as f32 -1.0, y as f32 - 0.5, z as f32 - 0.5),
                        Vector3f::new(x as f32 + 0.0 , y as f32 + 0.5, z as f32 + 0.5),
                    );
                    if b.get_block(block_registry).is_solid() && aabb.intersects(&block_aabb) {
                        return false;
                    }
                }
            }
        }
    }
    true
}