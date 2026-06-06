pub trait BlockLike {
    fn get_hardness(&self)->f32;
    /// 是否为固体方块
    fn is_solid(&self)->bool;
    /// 是否为半透明方块
    fn is_transparent(&self)->bool;
}

pub struct Air;
impl BlockLike for Air {
    fn get_hardness(&self)->f32 {
        0.0
    }

    fn is_solid(&self)->bool {
        false
    }

    fn is_transparent(&self)->bool {
        true
    }
}
pub struct Dirt;
impl BlockLike for Dirt {
    fn get_hardness(&self)->f32 {
        1.0
    }

    fn is_solid(&self)->bool {
        true
    }

    fn is_transparent(&self)->bool {
        false
    }
}
pub struct Stone;
impl BlockLike for Stone {
    fn get_hardness(&self)->f32 {
        2.0
    }

    fn is_solid(&self)->bool {
        true
    }

    fn is_transparent(&self)->bool {
        false
    }
}
pub struct GrassBlock;
impl BlockLike for GrassBlock {
    fn get_hardness(&self)->f32 {
        1.0
    }

    fn is_solid(&self)->bool {
        true
    }

    fn is_transparent(&self)->bool {
        false
    }
}