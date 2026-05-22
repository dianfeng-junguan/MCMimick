use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use ndarray::{Array1, Array2, arr1};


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
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Vector3fDeprecated{
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
implement_addsub!(Vector3fDeprecated,x,y,z);
impl Vector3fDeprecated {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn multiply(&mut self, value:f32){
        self.x*=value;
        self.y*=value;
        self.z*=value;
    }
    pub fn div(&mut self, value:f32){
        self.x/=value;
        self.y/=value;
        self.z/=value;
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
}
impl Into<[f32;3]> for Vector3fDeprecated {
    fn into(self) -> [f32;3] {
        [self.x, self.y, self.z]
    }
}
impl From<[f32;3]> for Vector3fDeprecated {
    fn from(value: [f32;3]) -> Self {
        Vector3fDeprecated { x: value[0], y: value[1], z: value[2] }
    }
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
    pub fn multiply(&mut self, value:f32){
        self.x*=value;
        self.y*=value;
    }
    pub fn div(&mut self, value:f32){
        self.x/=value;
        self.y/=value;
    }
    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y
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

pub type Vector3f=Array1<f32>;
pub fn make_vec3(x:f32,y:f32,z:f32)->Vector3f{
    Vector3f::from(vec![x,y,z])
}
pub type Matrix4f=Array2<f32>;
pub fn make_mat4(mat:[[f32;4];4])->Matrix4f{
    Matrix4f::from(mat.to_vec())
}
pub type Matrix3f=Array2<f32>;
pub fn make_mat3(mat:[[f32;3];3])->Matrix3f{
    Matrix3f::from(mat.to_vec())
}
pub type Vector2i=Array1<i32>;
pub fn make_vec2i(x:i32,y:i32)->Vector2i{
    Vector2i::from(vec![x,y])
}
