use std::{hash::Hash, num, ops::{Add, AddAssign, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Sub, SubAssign}};
use paste::paste;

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
pub trait VectorProduct<T, const N:usize>:VectorBetweenSlice<T,N> {
    fn dot(&self, rhs:&Self)->T;
    fn multiply_respectively(&self, rhs:Self)->Self;
}
pub trait Normalizable {
    fn normalize(&self) -> Self;
}
/// 一次性实现所有向量属性的快捷trait
pub trait VectorLike<T, const N: usize>:BasicVectorOperations+ScalarMultiplyDiv<T>+VectorProduct<T,N>+VectorBetweenSlice<T,N>+Normalizable {
    
}
//===================================================================================================
/// M: row, N:column
pub trait MatrixBetweenSlice<T, const M: usize,const N: usize> {
    fn to_slice(&self)->[[T;N];M];
    fn from_slice(v:[[T;N];M])->Self;
}
pub trait MatrixOperations<T,V, const M: usize,const N: usize> {
    fn multiply(&self, rhs:&V)->V;
    fn multiply_respectively(&self, rhs:&Self)->Self;
    fn multiply_scalar(&self, v:T)->Self;

    fn inverse(&self)->Self;
    fn transpose(&self)->Self;
    
}
pub trait MatrixValues<T, const M: usize,const N: usize>  {
    fn id()->Self;
    fn diagonal(v:T)->Self;
    fn zeros()->Self;
    fn ones()->Self;
}
pub trait MatrixLike<T,V,const M: usize,const N: usize>:MatrixBetweenSlice<T,M,N>+MatrixOperations<T,V,M,N>+MatrixValues<T,M,N>{}
//===================================================================================================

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
}
implement_getter_setter!(Vector2i, i32, x, y);
implement_addsub!(Vector2i,x,y);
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
pub struct Vector2f {
    x: f32,
    y: f32,
}
implement_addsub!(Vector2f, x, y);
impl Vector2f {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
implement_getter_setter!(Vector2f, f32, x, y);
impl VectorLike<f32,2> for Vector2f {
    
}
impl BasicVectorOperations for Vector2f {
    fn length(&self)->f32 {
        (self.x.powi(2)+self.y.powi(2)).sqrt()
    }

    fn distance_to(&self, v:&Vector2f)->f32{
        ((self.x-v.x).powi(2)+(self.y-v.y).powi(2)).sqrt()
    }
}
impl VectorProduct<f32,2> for Vector2f {
    fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    fn multiply_respectively(&self, rhs:Self)->Self {
        Self::new(self.x*rhs.x, self.y*rhs.y)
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
impl VectorBetweenSlice<f32, 2> for Vector2f {
    fn to_slice(&self) -> [f32; 2] {
        [self.x, self.y]
    }
    
    fn from_slice(v:[f32;2])->Self {
        Vector2f {
            x: v[0],
            y: v[1],
        }
    }
}
impl Normalizable for Vector2f {
    fn normalize(&self) -> Self {
        let l=self.length();
        Self::new(self.x/l, self.y/l)
    }
}
impl From<Vector2i> for Vector2f {
    fn from(value: Vector2i) -> Self {
        Vector2f::new(value.get_x() as f32, value.get_y() as f32)
    }
}

#[derive(Clone, Debug)]
pub struct Vector3f {
    x: f32,
    y: f32,
    z: f32,
}
implement_getter_setter!(Vector3f,f32, x, y, z);
implement_addsub!(Vector3f, x, y, z);
impl Vector3f {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn zero()->Self {
        Self::new(0.0,0.0,0.0)
    }
    pub fn cross(&self, other: &Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
    
}
impl VectorLike<f32,3> for Vector3f {
    
}
impl BasicVectorOperations for Vector3f {
    fn distance_to(&self, v:&Vector3f)->f32 {
        let dx = self.x - v.x;
        let dy = self.y - v.y;
        let dz = self.z - v.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
    
    fn length(&self)->f32 {
        (self.x.powi(2)+self.y.powi(2)+self.z.powi(2)).sqrt()
    }
}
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
pub struct Vector4f{
    x:f32,
    y:f32,
    z:f32,
    w:f32
}
impl Vector4f {
    pub fn new(x:f32,y:f32,z:f32,w:f32)->Self {
        Self { x, y, z, w }
    }
}
impl VectorBetweenSlice<f32,4> for Vector4f {
    fn to_slice(&self)->[f32;4] {
        [self.x,self.y,self.z,self.w]
    }

    fn from_slice(v:[f32;4])->Self {
        Self::new( v[0], v[1], v[2], v[3] )
    }
}
macro_rules! define_matrix_type {
    ($type_name:ident,$size:literal,$mul_vector_type:ident) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct $type_name {
            data: [[f32;$size];$size],
        }
        impl $type_name {
            pub fn new(mat: [[f32; $size]; $size]) -> Self {
                Self { data: mat }
            }

        }
        impl MatrixLike<f32, $mul_vector_type,$size,$size> for $type_name {
            
        }
        impl MatrixBetweenSlice<f32,$size,$size> for $type_name {
            fn to_slice(&self)->[[f32;$size];$size] {
                self.data.clone()
            }

            fn from_slice(v:[[f32;$size];$size])->Self {
                $type_name::new(v)
            }
        }
        impl MatrixValues<f32,$size,$size> for $type_name {
            fn id() -> Self {
                Self::diagonal(1.0)
            }

            fn diagonal(v:f32)->Self {
                let mut sl=Self::zeros();
                for i in 0..$size{
                    sl[i][i]=v;
                }
                sl
            }

            fn zeros()->Self {
                Self::new([[0.0;$size];$size])
            }

            fn ones()->Self {
                Self::new([[1.0;$size];$size])
            }
        }
        impl MatrixOperations<f32,$mul_vector_type, $size,$size> for $type_name {
            fn multiply(&self, rhs:&$mul_vector_type)->$mul_vector_type {
                let mut res=[0.0;$size];
                let sl=rhs.to_slice();
                for row in 0..$size {
                    for col in 0..$size {
                        res[row]+=self[row][col]*sl[col];
                    }
                }
                $mul_vector_type::from_slice(res)
            }

            fn multiply_respectively(&self, rhs:&Self)->Self {
                let mut newone=self.clone();
                for row in 0..$size {
                    for col in 0..$size {
                        newone[row][col]*=rhs[row][col];
                    }
                }
                newone
            }

            fn multiply_scalar(&self, v:f32)->Self {
                let mut newone=self.clone();
                for row in 0..$size {
                    for col in 0..$size {
                        newone[row][col]*=v;
                    }
                }
                newone
            }

            fn inverse(&self)->Self {
                let m = self.to_slice();
                let mut aug = [[0.0f32; $size * 2]; $size];
                for row in 0..$size {
                    for col in 0..$size {
                        aug[row][col] = m[row][col];
                    }
                    aug[row][row + $size] = 1.0;
                }

                let eps = 1.0e-6f32;
                for i in 0..$size {
                    let mut pivot_row = i;
                    let mut pivot_val = aug[i][i].abs();
                    for r in (i + 1)..$size {
                        let v = aug[r][i].abs();
                        if v > pivot_val {
                            pivot_val = v;
                            pivot_row = r;
                        }
                    }

                    if pivot_val <= eps {
                        return Self::zeros();
                    }

                    if pivot_row != i {
                        let tmp = aug[i];
                        aug[i] = aug[pivot_row];
                        aug[pivot_row] = tmp;
                    }

                    let pivot = aug[i][i];
                    for c in 0..($size * 2) {
                        aug[i][c] /= pivot;
                    }

                    for r in 0..$size {
                        if r == i {
                            continue;
                        }
                        let factor = aug[r][i];
                        if factor == 0.0 {
                            continue;
                        }
                        for c in 0..($size * 2) {
                            aug[r][c] -= factor * aug[i][c];
                        }
                    }
                }

                let mut inv = [[0.0f32; $size]; $size];
                for row in 0..$size {
                    for col in 0..$size {
                        inv[row][col] = aug[row][col + $size];
                    }
                }

                Self::new(inv)
            }

            fn transpose(&self)->Self {
                let mut newone=self.clone();
                for row in 0..$size {
                    for col in 0..$size {
                        newone[row][col]*=self[col][row];
                    }
                }
                newone
            }
        }
    }
}
define_matrix_type!(Matrix4f,4, Vector4f);
implement_deref!(Matrix4f, [[f32;4];4], data);
impl Matrix4f {
    pub fn translate(&self, x: f32, y: f32, z: f32)->Self{
        let mut mat=self.clone();
        mat[3][0]+=x;
        mat[3][1]+=y;
        mat[3][2]+=z;
        mat
    }
}
define_matrix_type!(Matrix3f,3, Vector3f);
implement_deref!(Matrix3f, [[f32;3];3], data);


#[derive(Clone, Debug, PartialEq)]
pub struct EulerAngle {
    //z
    pub z: f32,
    // y
    pub y: f32,
    // x
    pub x: f32,
}
implement_addsub!(EulerAngle, z, y, x);
implement_getter_setter!(EulerAngle, f32, x, y ,z);
impl EulerAngle {
    pub fn new(z: f32, y: f32, x: f32) -> Self {
        Self { z, y, x }
    }
    pub fn by_axis(z: f32, y: f32, x: f32) -> Self {
        Self { z, y, x }
    }
    pub fn rotate(&self, x: f32, y: f32, z: f32) -> Self {
        Self {
            z: self.z + z,
            y: self.y + y,
            x: self.x + x,
        }
    }
}

//====================================================
pub fn within(v:f32, min:f32, max:f32, contains_border:bool)->bool{
    if contains_border {
        min<=v&&max>=v
    }else {
        min<v&&max>v
    }
}