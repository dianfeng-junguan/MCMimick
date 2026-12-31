use crate::{mathutil::{EulerAngle, Vector3f}, world::World};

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
pub trait Gravity {
    fn get_gravity(&self)->f32;
    fn is_on_ground(&self,world:&World)->bool;
}
