use std::ops::Add;

use crate::{
    mathutil::{EulerAngle, Vector3f, VectorBetweenSlice, within},
    registry::BlockRegistry,
    utils::BlockPos,
    world::World,
};

pub trait Transform {
    fn get_position(&self) -> Vector3f;
    fn set_position(&mut self, position: Vector3f);
    fn offset(&mut self, delta: Vector3f);

    fn get_velocity(&self) -> Vector3f;
    fn set_velocity(&mut self, velocity: Vector3f);
    fn add_velocity(&mut self, velocity: Vector3f);

    fn get_rotation(&self) -> EulerAngle;
    fn set_rotation(&mut self, rotation: EulerAngle);
    fn rotate(&mut self, rotation: EulerAngle);
    fn get_direction(&self) -> Vector3f;

    /// get the speed of voluntary movement
    fn get_movement_speed(&self) -> f32;
    fn set_movement_speed(&mut self, speed: f32);
}
pub trait Collidable {
    fn get_collision_box(&self) -> &CollisionBox;
}
pub trait EntityLike: Transform {
    fn get_gravity(&self) -> f32 {
        0.003
    }
    fn get_jump_speed(&self) -> f32 {
        // 使得能跳上1.25格
        (self.get_gravity() * 2.5).sqrt()
    }
}
pub trait CollidableEntity: EntityLike + Collidable {
    fn is_on_ground(&self, world: &mut World, block_registry: &BlockRegistry) -> bool;
}
#[derive(Clone, Debug)]
pub struct CollisionBox {
    pub min: Vector3f,
    pub max: Vector3f,
}
impl CollisionBox {
    pub fn new(min: Vector3f, max: Vector3f) -> Self {
        Self {
            min: Vector3f::new(
                min.get_x().min(max.get_x()),
                min.get_y().min(max.get_y()),
                min.get_z().min(max.get_z()),
            ),
            max: Vector3f::new(
                min.get_x().max(max.get_x()),
                min.get_y().max(max.get_y()),
                min.get_z().max(max.get_z()),
            ),
        }
    }
    pub fn length(&self) -> Vector3f {
        Vector3f::new(
            self.max.get_x() - self.min.get_x(),
            self.max.get_y() - self.min.get_y(),
            self.max.get_z() - self.min.get_z(),
        )
    }
    /// 是否相交
    pub fn intersects(&self, another: &CollisionBox) -> bool {
        // 当三个方向投影都重叠，则是真正的重叠
        self.min.get_x() < another.max.get_x()
            && self.max.get_x() > another.min.get_x()
            && self.min.get_y() < another.max.get_y()
            && self.max.get_y() > another.min.get_y()
            && self.min.get_z() < another.max.get_z()
            && self.max.get_z() > another.min.get_z()
    }
    /// 获取相交区域
    pub fn get_intersection(&self, another: &CollisionBox) -> Option<CollisionBox> {
        let minv = self.min.get_x().min(another.min.get_x());
        let maxv = self.max.get_x().max(another.max.get_x());
        // 求出重叠部分。各自长度之和减去合并之后长度为重叠长度
        let intx = ((self.max.get_x() - self.min.get_x())
            + (another.max.get_x() - another.min.get_x())
            - (maxv - minv)).max(0.0);

        let minv = self.min.get_y().min(another.min.get_y());
        let maxv = self.max.get_y().max(another.max.get_y());
        let inty = ((self.max.get_y() - self.min.get_y())
            + (another.max.get_y() - another.min.get_y())
            - (maxv - minv)).max(0.0);

        let minv = self.min.get_z().min(another.min.get_z());
        let maxv = self.max.get_z().max(another.max.get_z());
        let intz = ((self.max.get_z() - self.min.get_z())
            + (another.max.get_z() - another.min.get_z())
            - (maxv - minv)).max(0.0);

        let inter_size = [intx, inty, intz];
        if inter_size.iter().any(|v| within(*v, -1e-2, 1e-2, false)) {
            return None;
        }
        // 计算相交区的基点
        let border_points = [
            (another, self.min.to_slice()),
            (another, self.max.to_slice()),
            (self, another.min.to_slice()),
            (self, another.max.to_slice()),
        ];
        let mut minvec = [0.0; 3];
        let mut maxvec = [0.0; 3];
        let mut flag=true;
        let mut get_intersec_axis = |index: usize| {
            // 哪些点落在了另一个区内
            let mut points_inside = vec![];
            for (the_other, point) in border_points {
                // 这个点在另一个区域内
                let anomin=the_other.min.to_slice();
                let anomax=the_other.max.to_slice();
                if within(
                    point[index],
                    anomin[index],
                    anomax[index],
                    true,
                ) {
                    points_inside.push(point[index]);
                }
            }
            assert!(
                points_inside.len() != 1,
                "number of border points within the intersection == 1, which is impossible"
            );
            // 取小的作为基点
            if points_inside.len()==0 {
                flag=false;
                return;
            }
            minvec[index] = points_inside[0].min(points_inside[1]);
            maxvec[index] = minvec[index] + inter_size[index];
        };
        get_intersec_axis(0);
        get_intersec_axis(1);
        get_intersec_axis(2);
        if !flag {
            None
        }else {
            Some(CollisionBox::new(Vector3f::from_slice(minvec), Vector3f::from_slice(maxvec)))
        }

    }
}

/// 检查在这个方向以这个速度移动，下一步碰到物体的相交区
/// direction 的模长是有含义的，代表了一步移动这么长距离
pub fn check_movable(
    entity: &dyn CollidableEntity,
    direction: &Vector3f,
    world: &World,
    block_registry: &BlockRegistry,
) -> Option<CollisionBox> {
    let position_tried = entity.get_position().add(direction.clone());
    let aabb = {
        let mut v = entity.get_collision_box().clone();
        v.min += position_tried.clone();
        v.max += position_tried;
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
        max.get_x().ceil() as i32,
        max.get_y().ceil() as i32,
        max.get_z().ceil() as i32,
    );
    for x in min.get_x()..=max.get_x() {
        for y in min.get_y()..=max.get_y() {
            for z in min.get_z()..=max.get_z() {
                if let Some(b) = world.get_block(x, y, z) {
                    let block_aabb = CollisionBox::new(
                        Vector3f::new(x as f32 - 0.5, y as f32 - 0.5, z as f32 - 0.5),
                        Vector3f::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5),
                    );
                    if b.get_block(block_registry).is_solid() && aabb.intersects(&block_aabb) {
                        return Some(block_aabb);
                    }
                }
            }
        }
    }
    None
}
