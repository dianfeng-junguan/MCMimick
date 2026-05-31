use std::ops::{Add, AddAssign, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use ndarray::{Array1, Array2, arr1, arr2, arr3};


/// 实现加减法，乘除法因为矩阵、向量计算的特殊性需要额外实现
macro_rules! implement_addsub {
    ($struct_typename:ident,$($field:ident),+) => {
        impl Add for $struct_typename {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                $struct_typename {
                    $($field: self.$field + rhs.$field),+
                }
            }
        }
        impl AddAssign for $struct_typename {
            fn add_assign(&mut self, rhs: Self) {
                $(self.$field += rhs.$field);+
            }
        }
        impl Sub for $struct_typename {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                $struct_typename {
                    $($field: self.$field - rhs.$field),+
                }
            }
        }
        impl SubAssign for $struct_typename {
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$field -= rhs.$field);+
            }
        }
    };
}
pub trait ScalarMultiplyDiv<T> {
    fn multiply(&self, value:T)->Self;
    fn div(&self, value:T)->Self;
}
pub struct Vector2f{
    pub x: f32,
    pub y: f32,
}
implement_addsub!(Vector2f,x,y);
impl Vector2f {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y
    }
}
impl ScalarMultiplyDiv<f32> for Vector2f {
    fn multiply(&self, value:f32)->Self{
        Self { x: self.x * value, y: self.y * value }
    }
    fn div(&self, value:f32)->Self{
        Self { x: self.x / value, y: self.y / value }
    }
}
impl Into<[f32;2]> for Vector2f {
    fn into(self) -> [f32;2] {
        [self.x, self.y]
    }
}
impl From<[f32;2]> for Vector2f {
    fn from(value: [f32;2]) -> Self {
        Vector2f { x: value[0], y: value[1] }
    }
}
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Matrix4fDeprecated{
    pub m: [[f32; 4]; 4],
}
impl Into<[[f32;4];4]> for Matrix4fDeprecated {
    fn into(self) -> [[f32;4];4] {
        self.m
    }
}
impl From<[[f32;4];4]> for Matrix4fDeprecated {
    fn from(value: [[f32;4];4]) -> Self {
        Matrix4fDeprecated { m: value }
    }
}
#[macro_export]
macro_rules! implement_deref {
    ($struct_name:ident,$data_type:ty,$data:ident) => {
        
	impl Deref for $struct_name {
	    type Target=$data_type;

	    fn deref(&self) -> &Self::Target {
		&self.$data
	    }
	}
	impl DerefMut for $struct_name {
	    fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.$data
	    }
	}

    };
}

pub trait Normalizable {
    fn normalize(&self)->Self;
}

#[derive(Clone,Debug)]
pub struct Vector3f{
    pub x:f32,
    pub y:f32,
    pub z:f32,
}
implement_addsub!(Vector3f,x,y,z);

impl Vector3f {
    pub fn new(x:f32,y:f32,z:f32) -> Self {
	Self { x, y, z }
    }
    pub fn to_slice(&self)->[f32;3]{
	[self.x,self.y,self.z]
    }
    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    pub fn cross(&self, other: &Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
    pub fn multiply_respectively(&self, x:f32, y:f32, z:f32)->Self {
	Self::new(self.x*x, self.y*y, self.z*z)
    }
}
impl Normalizable for Vector3f {
    fn normalize(&self)->Self {
        let len=(self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt();
        let mut newone=self.clone();
        newone.x/=len;
        newone.y/=len;
        newone.z/=len;
        newone
    }
}
impl ScalarMultiplyDiv<f32> for Vector3f {
    fn multiply(&self, value:f32)->Self {
        Self { x: self.x * value, y: self.y * value, z: self.z * value }
    }

    fn div(&self, value:f32)->Self {
        Self { x: self.x / value, y: self.y / value, z: self.z / value }
    }
}
pub fn make_vec3(x:f32,y:f32,z:f32)->Vector3f{
    Vector3f::new(x,y,z)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix4f{
    data:Array2<f32>,
}
impl Matrix4f {
    pub fn new(mat:[[f32;4];4]) -> Self {
	Self { data:arr2(&mat) }
    }

    pub fn id()->Self {
	Self::new([
	    [1.0,0.0,0.0,0.0],
	    [0.0,1.0,0.0,0.0],
	    [0.0,0.0,1.0,0.0],
	    [0.0,0.0,0.0,1.0f32],
	])
    }
    pub fn to_slice(&self) ->[[f32;4];4]{
	let mut v=[[0.0f32;4];4];
	for i in 0..4{
	    for j in 0..4{
		v[i][j]=self.data[[i,j]];
	    }
	}
	v
    }
}
implement_deref!(Matrix4f,Array2<f32>,data);

pub fn make_mat4(mat:[[f32;4];4])->Matrix4f{
    Matrix4f::new(mat)
}
pub type Matrix3f=Array2<f32>;
pub fn make_mat3(mat:[[f32;3];3])->Matrix3f{
    Matrix3f::from(mat.to_vec())
}
#[derive(Clone,Debug, PartialEq, Eq)]
pub struct Vector2i{
    data:Array1<i32>
}
impl Vector2i {
    pub fn new(x:i32,y:i32) -> Self {
	Self { data: arr1(&[x,y]) }
    }

    pub fn get_x(&self)->i32{
        self.data[0]
    }
    pub fn get_y(&self)->i32{
        self.data[1]
    }
    pub fn set_x(&mut self, x:i32) {
        self.data[0] = x;
    }
    pub fn set_y(&mut self, y:i32) {
        self.data[1] = y;
    }
    pub fn distance_to(&self, other: &Self) -> f32 {
        let dx = (self.data[0] - other.data[0]) as f32;
        let dy = (self.data[1] - other.data[1]) as f32;
        (dx * dx + dy * dy).sqrt()
    }
}
implement_deref!(Vector2i,Array1<i32>,data);
pub fn make_vec2i(x:i32,y:i32)->Vector2i{
    Vector2i::new(x,y)
}

#[derive(Clone,Debug, PartialEq)]
pub struct EulerAngle{
    //z
    pub z:f32,
    // y
    pub y:f32,
    // x
    pub x:f32
}
impl EulerAngle {
    pub fn new(z:f32, y:f32, x:f32) -> Self {
        Self { z, y, x }
    }
    pub fn by_axis(z:f32, y:f32, x:f32) -> Self {
        Self { z, y, x }
    }
    pub fn get_x(&self)->f32{
        self.x
    }
    pub fn get_y(&self)->f32{
        self.y
    }
    pub fn get_z(&self)->f32{
        self.z
    }
    pub fn set_x(&mut self, x:f32) {
        self.x = x;
    }
    pub fn set_y(&mut self, y:f32) {
        self.y = y;
    }
    pub fn set_z(&mut self, z:f32) {
        self.z = z;
    }
    pub fn rotate(&self, x:f32, y:f32, z:f32)->Self {
        Self { z: self.z+z, y: self.y+y, x: self.x+x }
    }
}
implement_addsub!(EulerAngle,z,y,x);


