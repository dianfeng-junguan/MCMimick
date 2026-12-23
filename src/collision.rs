use crate::mathutil::Vector3f;

/// 长方体碰撞箱。
#[derive(Clone)]
pub struct AABB{
    pub min: Vector3f,
    pub max: Vector3f
}
impl AABB {
    pub fn new(min:Vector3f,max:Vector3f)->Self{
        Self { min, max }
    }
    fn calc_axis_overlap(min1:f32,max1:f32,min2:f32,max2:f32, increasing_direction:bool)->f32{
        let sign = if increasing_direction {1} else {-1};
        let midx1 = (min1+max1)/2.0;
        let midx2 = (min2+max2)/2.0;
        let lx1 = (max1-min1)/2.0;
        let lx2 = (max2-min2)/2.0;
        let overlapx = ((lx2+lx1)-(midx1-midx2).abs()).max(0.0);
        overlapx
    }
    pub fn calc_overlap(&self, aabb:&AABB)->Vector3f{
        let midx1 = (self.min.get_x()+self.max.get_x())/2.0;
        let midx2 = (aabb.min.get_x()+aabb.max.get_x())/2.0;
        let lx1 = (self.max.get_x()-self.min.get_x())/2.0;
        let lx2 = (aabb.max.get_x()-aabb.min.get_x())/2.0;
        let overlapx = ((lx2+lx1)-(midx1-midx2).abs()).max(0.0);
        
        let midy1 = (self.min.get_y()+self.max.get_y())/2.0;
        let midy2 = (aabb.min.get_y()+aabb.max.get_y())/2.0;
        let ly1 = (self.max.get_y()-self.min.get_y())/2.0;
        let ly2 = (aabb.max.get_y()-aabb.min.get_y())/2.0;
        let overlapy = ((ly2+ly1)-(midy1-midy2).abs()).max(0.0);
        
        let midz1 = (self.min.get_z()+self.max.get_z())/2.0;
        let midz2 = (aabb.min.get_z()+aabb.max.get_z())/2.0;
        let lz1 = (self.max.get_z()-self.min.get_z())/2.0;
        let lz2 = (aabb.max.get_z()-aabb.min.get_z())/2.0;
        let overlapz = ((lz2+lz1)-(midz1-midz2).abs()).max(0.0);

        if overlapx==0.0 || overlapy==0.0 || overlapz==0.0 {
            return Vector3f::new(0.0, 0.0, 0.0);
        }
        Vector3f::new(overlapx, overlapy, overlapz)
    }
}
/// 一个复杂碰撞体
#[derive(Clone)]
pub struct CollisionShape{
    pub boxes:Vec<AABB>
}
impl CollisionShape {
    pub fn new(boxes:Vec<AABB>)->Self {
        Self { boxes }
    }
    pub fn single(aabb:AABB)->Self{
        Self { boxes: vec![aabb] }
    }
    /// 计算和另一个碰撞形状的重叠程度，返回Vector3f，表示三个方向上重叠的最大距离。
    pub fn calc_overlap(&self, col:CollisionShape)->Vector3f{
        let mut ox: f32=0.0;
        let mut oy: f32=0.0;
        let mut oz: f32=0.0;
        for aabb in self.boxes.iter() {
            for aabb2 in col.boxes.iter() {
                let o = aabb.calc_overlap(aabb2);
                ox = ox.max(o.get_x());
                oy = oy.max(o.get_y());
                oz = oz.max(o.get_z());
            }
        }
        Vector3f::new(ox, oy, oz)
    }
    pub fn get_max_x(&self) ->f32{
        let mut maxx=0.0f32;
        for aabb in self.boxes.iter() {
            maxx=maxx.max(aabb.max.get_x());
        }
        maxx
    }
    pub fn get_max_y(&self) ->f32{
        let mut maxx=0.0f32;
        for aabb in self.boxes.iter() {
            maxx=maxx.max(aabb.max.get_y());
        }
        maxx
    }
    pub fn get_max_z(&self) ->f32{
        let mut maxx=0.0f32;
        for aabb in self.boxes.iter() {
            maxx=maxx.max(aabb.max.get_z());
        }
        maxx
    }
    
    pub fn get_min_x(&self) ->f32{
        let mut minx=0.0f32;
        for aabb in self.boxes.iter() {
            minx=minx.min(aabb.min.get_x());
        }
        minx
    }
    pub fn get_min_y(&self) ->f32{
        let mut minx=0.0f32;
        for aabb in self.boxes.iter() {
            minx=minx.min(aabb.min.get_y());
        }
        minx
    }
    pub fn get_min_z(&self) ->f32{
        let mut minx=0.0f32;
        for aabb in self.boxes.iter() {
            minx=minx.min(aabb.min.get_z());
        }
        minx
    }
}
pub trait Collidable {
    fn get_collision_shape(&self);
}