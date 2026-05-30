use std::ops::{Deref, DerefMut};

use ndarray::Array1;

use crate::mathutil::{Vector3f, make_vec3};


#[derive(Clone, Copy, Debug)]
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
	    Direction::NORTH=>make_vec3(0.0, 0.0, 1.0),
	    Direction::SOUTH=>make_vec3(0.0, 0.0, -1.0),
	    Direction::WEST=>make_vec3(-1.0, 0.0, 0.0),
	    Direction::EAST=>make_vec3(1.0, 0.0, 0.0),
	    Direction::UP=>make_vec3(0.0, 1.0, 0.0),
	    Direction::DOWN=>make_vec3(0.0, -1.0, 0.0),
	}

    }
}
impl Into<Array1<i32>> for Direction {
    fn into(self) -> Array1<i32> {
        match self {
	    Direction::NORTH=>ndarray::arr1(&[0, 0, 1]),
	    Direction::SOUTH=>ndarray::arr1(&[0, 0, -1]),
	    Direction::WEST=>ndarray::arr1(&[-1, 0, 0]),
	    Direction::EAST=>ndarray::arr1(&[1, 0, 0]),
	    Direction::UP=>ndarray::arr1(&[0, 1, 0]),
	    Direction::DOWN=>ndarray::arr1(&[0, -1, 0]),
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
    pos:Array1<i32>,
}
impl BlockPos {
    pub fn new(x:i32,y:i32,z:i32) -> Self {
	Self { pos: ndarray::arr1(&[x,y,z])  }
    }
    pub fn get_x(&self)->i32{self.pos[0]}
    pub fn get_y(&self)->i32{self.pos[1]}
    pub fn get_z(&self)->i32{self.pos[2]}
    
    pub fn set_x(&mut self,v:i32){self.pos[0]=v;}
    pub fn set_y(&mut self,v:i32){self.pos[1]=v;}
    pub fn set_z(&mut self,v:i32){self.pos[2]=v;}
    pub fn offset(&self,d:Direction)->Self{
	let dvec:Array1<i32>=d.into();
	let newpos=&self.pos+&dvec;
	let mut newself=self.clone();
	newself.pos=newpos;
	newself
    }
}

impl Deref for BlockPos {
    type Target=Array1<i32>;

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
