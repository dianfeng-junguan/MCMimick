use std::{collections::BTreeMap, fs::OpenOptions, io::{Cursor, Read}};

use glium::{Texture2d, glutin::{display::Display, surface::WindowSurface}, texture::{RawImage2d, Texture2dArray, texture2d}, uniforms::{MagnifySamplerFilter, MinifySamplerFilter, Sampler}};
use rusttype::Font;

use crate::utils::Identifier;

pub const TEXTURE_PATH:&str="textures/";
pub fn resource_path(relative_path:&str)->String{
    TEXTURE_PATH.to_string()+relative_path
}
pub struct Texture{
    pub id:Identifier,
    pub dimensions:(u32,u32),
    pub raw_data:Vec<u8>
}
impl Texture {
    pub fn new(id:Identifier,raw_data:Vec<u8>,dimensions:(u32,u32)) -> Self {
	Self { id, raw_data, dimensions }
    }
}
pub struct TextureManager {
    pub textures:Vec<Texture>,
    texture_array:Texture2dArray
}
impl TextureManager {
    pub fn new(display:&glium::Display<WindowSurface>) -> Self {
	let mut texman=Self {
	    textures:Vec::new(),
	    texture_array: Texture2dArray::new(display, vec![RawImage2d::from_raw_rgb(vec![0.0f32,0.0f32,0.0f32],(1,1))]).unwrap()
	};
	// 初始化
	texman.load_texture(&resource_path("block/dirt.png"),Identifier::new("dirt"), display);
	texman.load_texture(&resource_path("block/stone.png"),Identifier::new("stone"), display);
	texman.load_texture(&resource_path("block/grass_block_top.png"),Identifier::new("grass_block_top"), display);
	texman.load_texture(&resource_path("block/grass_block_side.png"),Identifier::new("grass_block_side"), display);
	texman
    }
    pub fn load_texture(&mut self, path:&str, name:Identifier, display:&glium::Display<WindowSurface>){
	let (rawimage,dimensions)=load_into_raw(path);
	
	self.textures.push(Texture::new(name, rawimage,dimensions));
	let textarr=self.textures.iter().map(|t| RawImage2d::from_raw_rgba_reversed(&t.raw_data,t.dimensions)).collect();
	self.texture_array=Texture2dArray::new(display, textarr).unwrap();
    }
    
    pub fn get_texture(&self, name:Identifier) -> Option<&Texture> {
        self.textures.iter().find(|t| t.id==name)
    }
    pub fn get_texture_index(&self, name:Identifier)->Option<usize>{
	self.textures.iter().enumerate().find(|(_,t)| t.id==name).map(|(i,_)| i)
    }
    
    /// 用列表中的所有材质填充传入的Texture2dArray
    pub fn get_texture_array(&self,display:&glium::Display<WindowSurface>)->&Texture2dArray{
	&self.texture_array
    }
    
}
fn load_into_raw(path:&str)->(Vec<u8>,(u32,u32)){
    let mut content_buffer=Vec::<u8>::new();
    OpenOptions::new().read(true).open(path).expect(&format!("failed to open texture file {}",path)).read_to_end(&mut content_buffer).expect(&format!("failed to read texture file {}",path));
    let image=image::load(Cursor::new(content_buffer), image::ImageFormat::Png).expect("failed to load the image").to_rgba8(); 
    let dimensions=image.dimensions();   
    (image.into_raw(),dimensions)
}
pub fn load_into_texture2d(path:&str,display:&glium::Display<WindowSurface>)->Texture2d{
    let mut content_buffer=Vec::<u8>::new();
    OpenOptions::new().read(true).open(path).expect(&format!("failed to open texture file {}",path)).read_to_end(&mut content_buffer).expect(&format!("failed to read texture file {}",path));
    let image=image::load(Cursor::new(content_buffer), image::ImageFormat::Png).expect("failed to load the image").to_rgba8(); 
    let dimensions=image.dimensions();   
    let texture=texture2d::Texture2d::new(display, glium::texture::RawImage2d::from_raw_rgba_reversed(&image.into_raw(), dimensions)).expect("failed to load texture from image");
    texture
}
pub struct FontManager{
    fonts:Vec<Font<'static>>
}
impl FontManager {
    pub fn new()->Self{
        Self { 
            fonts: Vec::new()
        }
    }
    pub fn load_fonts(&mut self){
        self.fonts.push(Font::try_from_vec({
            std::fs::read(&resource_path("font/iosevka.ttc")).expect("failed to read to font file")
        }).expect("failed to load the font"));
    }
    pub fn get_font(&self,index:usize)->&Font<'static> {
        self.fonts.get(index).unwrap()
    }
}