use std::{collections::BTreeMap, fs::OpenOptions, io::{Cursor, Read}};

use glium::{Texture2d, glutin::surface::WindowSurface, texture::texture2d};

pub struct TextureManager {
    textures:BTreeMap<String, texture2d::Texture2d>,
}
impl TextureManager {
    pub fn new(display:&glium::Display<WindowSurface>) -> Self {
	let mut texman=Self { textures:BTreeMap::new() };
	// 初始化
	let texture=load_into_texture2d("dirt.png", display);
	texman.set_texture("dirt", texture);
	texman
    }

    pub fn set_texture(&mut self, name: &str, texture: texture2d::Texture2d) {
        self.textures.insert(name.to_string(), texture);
    }
    pub fn get_texture(&self, name: &str) -> Option<&texture2d::Texture2d> {
        self.textures.get(name)
    }
}

pub fn load_into_texture2d(path:&str,display:&glium::Display<WindowSurface>)->Texture2d{
    let mut content_buffer=Vec::<u8>::new();
    OpenOptions::new().read(true).open(path).expect(&format!("failed to open texture file {}",path)).read_to_end(&mut content_buffer).expect(&format!("failed to read texture file {}",path));
    let image=image::load(Cursor::new(content_buffer), image::ImageFormat::Png).expect("failed to load the image").to_rgba8(); 
    let dimensions=image.dimensions();   
    let texture=texture2d::Texture2d::new(display, glium::texture::RawImage2d::from_raw_rgba_reversed(&image.into_raw(), dimensions)).expect("failed to load texture from image");
    texture
}
