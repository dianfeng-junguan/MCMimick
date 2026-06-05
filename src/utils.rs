use std::ops::{Deref, DerefMut};

use ndarray::Array1;

use crate::mathutil::{Vector3f, Vector3i};


#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    UP,
    DOWN,
    WEST,
    EAST,
    NORTH,
    SOUTH,
    
}
impl Into<Vector3f> for Direction {
    fn into(self) -> Vector3f {
        match self {
	    Direction::NORTH=>Vector3f::new(0.0, 0.0, 1.0),
	    Direction::SOUTH=>Vector3f::new(0.0, 0.0, -1.0),
	    Direction::WEST=>Vector3f::new(-1.0, 0.0, 0.0),
	    Direction::EAST=>Vector3f::new(1.0, 0.0, 0.0),
	    Direction::UP=>Vector3f::new(0.0, 1.0, 0.0),
	    Direction::DOWN=>Vector3f::new(0.0, -1.0, 0.0),
	}

    }
}
impl Into<Vector3i> for Direction {
    fn into(self) -> Vector3i {
        match self {
	    Direction::NORTH=>Vector3i::new(0, 0, 1),
	    Direction::SOUTH=>Vector3i::new(0, 0, -1),
	    Direction::WEST=>Vector3i::new(-1, 0, 0),
	    Direction::EAST=>Vector3i::new(1, 0, 0),
	    Direction::UP=>Vector3i::new(0, 1, 0),
	    Direction::DOWN=>Vector3i::new(0, -1, 0),
	}
    }
    }
pub fn get_directions()->[Direction;6]{
    [
	Direction::UP,
	Direction::DOWN,
	Direction::WEST,
	Direction::EAST,
	Direction::NORTH,
	Direction::SOUTH,
    ]
}
#[derive(Clone, Debug)]
pub struct BlockPos{
    pos:Vector3i,
}
impl BlockPos {
    pub fn new(x:i32,y:i32,z:i32) -> Self {
	Self { pos: Vector3i::new(x, y, z)  }
    }
    pub fn offset(&self,d:Direction)->Self{
        let newpos=self.pos.clone()+d.into();
        let mut newself=self.clone();
        newself.pos=newpos;
        newself
    }
}

impl Deref for BlockPos {
    type Target=Vector3i;

    fn deref(&self) -> &Self::Target {
        &self.pos
    }
}
impl DerefMut for BlockPos {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.pos
    }
}

/// 标识符，表示游戏内的一个资源，包装了字符串，提供一些在字符串之上的一些功能。
#[derive(Clone,Debug,PartialEq, Eq, PartialOrd, Ord)]
pub struct Identifier{
    data:String
}
impl Identifier {
    pub fn new(v:&str) -> Self {
	Self { data:v.to_string() }
    }
}
implement_deref!(Identifier,String,data);
