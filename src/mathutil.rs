use std::{hash::Hash, num, ops::{Add, AddAssign, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Sub, SubAssign}};
use paste::paste;
use ndarray::{Array1, Array2, arr1, arr2, arr3};

#[macro_export]
macro_rules! implement_deref {
    ($struct_name:ident,$data_type:ty,$data:ident) => {
        impl Deref for $struct_name {
            type Target = $data_type;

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

/// 快捷实现getter setter
macro_rules! implement_getter_setter {
    ($struct_name:ident,$member_type:ty,$($member:ident),+) => {
        paste!{
                impl $struct_name{
                $(pub fn [<get_ $member>](&self)->$member_type{
                    self.$member
                })+
                $(
                    pub fn [<set_ $member>](&mut self, v:$member_type){
                        self.$member=v;
                    }
                )+
            }
        }
    };
}
pub trait BasicVectorOperations {
    fn length(&self)->f32;
    fn distance_to(&self, v:&Self)->f32;

}

pub trait ScalarMultiplyDiv<T> {
    fn multiply(&self, value: T) -> Self;
    fn div(&self, value: T) -> Self;
}
pub trait VectorBetweenSlice<T,const N:usize> {
    fn to_slice(&self)->[T;N];
    fn from_slice(v:[T;N])->Self;
}
/// M: row, N:column
pub trait MatrixBetweenSlice<T, const M: usize,const N: usize> {
    fn to_slice(&self)->[[T;N];M];
    fn from_slice(v:[[T;N];M])->Self;
}
pub trait VectorProduct<T, const N:usize>:VectorBetweenSlice<T,N> {
    fn dot(&self, rhs:&Self)->T;
    fn multiply_respectively(&self, rhs:Self)->Self;
}
pub struct Vector2f {
    x: f32,
    y: f32,
}
implement_addsub!(Vector2f, x, y);
impl Vector2f {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y
    }
}
implement_getter_setter!(Vector2f, f32, x, y);
impl BasicVectorOperations for Vector2f {
    fn length(&self)->f32 {
        (self.x.powi(2)+self.y.powi(2)).sqrt()
    }

    fn distance_to(&self, v:&Vector2f)->f32{
        ((self.x-v.x).powi(2)+(self.y-v.y).powi(2)).sqrt()
    }
}
impl From<Vector2i> for Vector2f {
    fn from(value: Vector2i) -> Self {
        Vector2f::new(value.get_x() as f32, value.get_y() as f32)
    }
}
impl ScalarMultiplyDiv<f32> for Vector2f {
    fn multiply(&self, value: f32) -> Self {
        Self {
            x: self.x * value,
            y: self.y * value,
        }
    }
    fn div(&self, value: f32) -> Self {
        Self {
            x: self.x / value,
            y: self.y / value,
        }
    }
}
impl Into<[f32; 2]> for Vector2f {
    fn into(self) -> [f32; 2] {
        [self.x, self.y]
    }
}
impl From<[f32; 2]> for Vector2f {
    fn from(value: [f32; 2]) -> Self {
        Vector2f {
            x: value[0],
            y: value[1],
        }
    }
}

pub trait Normalizable {
    fn normalize(&self) -> Self;
}
#[derive(Clone, Debug)]
pub struct Vector3f {
    x: f32,
    y: f32,
    z: f32,
}
implement_addsub!(Vector3f, x, y, z);
impl VectorBetweenSlice<f32,3> for Vector3f {
    fn to_slice(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
    fn from_slice(v:[f32;3])->Self {
        Self::new(v[0], v[1], v[2])
    }
}
impl VectorProduct<f32,3> for Vector3f {
    fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    fn multiply_respectively(&self, rhs:Self) -> Self {
        let x=rhs.x;
        let y=rhs.y;
        let z=rhs.z;

        Self::new(self.x * x, self.y * y, self.z * z)
    }
}
impl Vector3f {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn cross(&self, other: &Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
    pub fn distance_to(&self, v:&Vector3f)->f32 {
        let dx = self.x - v.x;
        let dy = self.y - v.y;
        let dz = self.z - v.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
    
}
implement_getter_setter!(Vector3f,f32, x, y, z);

impl Normalizable for Vector3f {
    fn normalize(&self) -> Self {
        let len = (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt();
        let mut newone = self.clone();
        newone.x /= len;
        newone.y /= len;
        newone.z /= len;
        newone
    }
}
impl ScalarMultiplyDiv<f32> for Vector3f {
    fn multiply(&self, value: f32) -> Self {
        Self {
            x: self.x * value,
            y: self.y * value,
            z: self.z * value,
        }
    }

    fn div(&self, value: f32) -> Self {
        Self {
            x: self.x / value,
            y: self.y / value,
            z: self.z / value,
        }
    }
}
pub fn make_vec3(x: f32, y: f32, z: f32) -> Vector3f {
    Vector3f::new(x, y, z)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vector3i {
    x: i32,
    y: i32,
    z: i32,
}
implement_addsub!(Vector3i, x, y, z);
implement_getter_setter!(Vector3i, i32, x,y,z);
impl VectorBetweenSlice<i32,3> for Vector3i {
    fn to_slice(&self) -> [i32; 3] {
        [self.x, self.y, self.z]
    }
    
    fn from_slice(v:[i32;3])->Self {
        Self::new(v[0], v[1], v[2])
    }
    
}
impl VectorProduct<i32,3> for Vector3i {
    fn dot(&self, other: &Self) -> i32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    fn multiply_respectively(&self, rhs:Vector3i) -> Self {
        let x=rhs.x;
        let y=rhs.y;
        let z=rhs.z;
        Self::new(self.x * x, self.y * y, self.z * z)
    }
}
impl BasicVectorOperations for Vector3i {
    fn length(&self)->f32 {
        ((self.x.pow(2)+self.y.pow(2)+self.z.pow(2)) as f32).sqrt()
    }
    fn distance_to(&self, v:&Vector3i)->f32 {
        let dx = self.x - v.x;
        let dy = self.y - v.y;
        let dz = self.z - v.z;
        ((dx * dx + dy * dy + dz * dz) as f32).sqrt()
    }
}
impl Vector3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    
    pub fn cross(&self, other: &Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
}
impl Normalizable for Vector3i {
    fn normalize(&self) -> Self {
        let len = ((self.x.pow(2) + self.y.pow(2) + self.z.pow(2)) as f32).sqrt() as i32;
        let mut newone = self.clone();
        newone.x /= len;
        newone.y /= len;
        newone.z /= len;
        newone
    }
}
impl ScalarMultiplyDiv<i32> for Vector3i {
    fn multiply(&self, value: i32) -> Self {
        Self {
            x: self.x * value,
            y: self.y * value,
            z: self.z * value,
        }
    }

    fn div(&self, value: i32) -> Self {
        Self {
            x: self.x / value,
            y: self.y / value,
            z: self.z / value,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix4f {
    data: Array2<f32>,
}
impl Matrix4f {
    pub fn new(mat: [[f32; 4]; 4]) -> Self {
        Self { data: arr2(&mat) }
    }

    pub fn id() -> Self {
        Self::new([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0f32],
        ])
    }
    pub fn to_slice(&self) -> [[f32; 4]; 4] {
        let mut v = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                v[i][j] = self.data[[i, j]];
            }
        }
        v
    }
    pub fn translate(&self, x: f32, y: f32, z: f32)->Matrix4f{
        let mut mat=self.clone();
        mat[(3,0)]+=x;
        mat[(3,1)]+=y;
        mat[(3,2)]+=z;
        mat
    }
}
implement_deref!(Matrix4f, Array2<f32>, data);

pub fn make_mat4(mat: [[f32; 4]; 4]) -> Matrix4f {
    Matrix4f::new(mat)
}
pub type Matrix3f = Array2<f32>;
pub fn make_mat3(mat: [[f32; 3]; 3]) -> Matrix3f {
    Matrix3f::from(mat.to_vec())
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Vector2i {
    x:i32,
    y:i32
}
impl Vector2i {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,y,
        }
    }

    pub fn get_x(&self) -> i32 {
        self.x
    }
    pub fn get_y(&self) -> i32 {
        self.y
    }
    pub fn set_x(&mut self, x: i32) {
        self.x = x;
    }
    pub fn set_y(&mut self, y: i32) {
        self.y = y;
    }
}
impl BasicVectorOperations for Vector2i {
    fn length(&self)->f32 {
        ((self.x.pow(2)+self.y.pow(2)) as f32).sqrt()
    }

    fn distance_to(&self, v:&Self)->f32 {
        (((self.x-v.get_x()).pow(2)+(self.y-v.get_y()).pow(2)) as f32).sqrt()
    }
}
impl ScalarMultiplyDiv<i32> for Vector2i {
    fn multiply(&self, value: i32) -> Self {
        Self::new(self.x*value, self.y*value)
    }

    fn div(&self, value: i32) -> Self {
        Self::new(self.x/value, self.y/value)
    }
}
implement_addsub!(Vector2i,x,y);
pub fn make_vec2i(x: i32, y: i32) -> Vector2i {
    Vector2i::new(x, y)
}

#[derive(Clone, Debug, PartialEq)]
pub struct EulerAngle {
    //z
    pub z: f32,
    // y
    pub y: f32,
    // x
    pub x: f32,
}
impl EulerAngle {
    pub fn new(z: f32, y: f32, x: f32) -> Self {
        Self { z, y, x }
    }
    pub fn by_axis(z: f32, y: f32, x: f32) -> Self {
        Self { z, y, x }
    }
    pub fn get_x(&self) -> f32 {
        self.x
    }
    pub fn get_y(&self) -> f32 {
        self.y
    }
    pub fn get_z(&self) -> f32 {
        self.z
    }
    pub fn set_x(&mut self, x: f32) {
        self.x = x;
    }
    pub fn set_y(&mut self, y: f32) {
        self.y = y;
    }
    pub fn set_z(&mut self, z: f32) {
        self.z = z;
    }
    pub fn rotate(&self, x: f32, y: f32, z: f32) -> Self {
        Self {
            z: self.z + z,
            y: self.y + y,
            x: self.x + x,
        }
    }
}
implement_addsub!(EulerAngle, z, y, x);
