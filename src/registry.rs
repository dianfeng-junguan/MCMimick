use std::{error::Error, fmt::Display, sync::Arc};

use glium::texture;

use crate::{block::{Air, BlockLike, Dirt, GrassBlock, Stone}, utils::{self, Direction, Identifier}};

pub struct BlockTexture {
    pub top:Identifier,
    pub bottom:Identifier,
    pub front:Identifier,
    pub back:Identifier,
    pub left:Identifier,
    pub right:Identifier,
}
impl BlockTexture {
    pub fn new(top:Identifier,bottom:Identifier,front:Identifier,back:Identifier,left:Identifier,right:Identifier) -> Self {
	Self { top, bottom, front, back, left, right  }
    }
    pub fn simple(texture:Identifier)->Self{
	Self::new(texture.clone(), texture.clone(), texture.clone(), texture.clone(), texture.clone(), texture)
    }
    pub fn pillar(top:Identifier,bottom:Identifier,side:Identifier)->Self{
	Self::new(top, bottom, side.clone(), side.clone(), side.clone(), side)
    }
    pub fn simple_pillar(topbottom:Identifier,side:Identifier)->Self{
	Self::pillar(topbottom.clone(), topbottom, side)
    }
    pub fn get_face_texture(&self, direction:Direction)->Identifier{
	match direction {
	    Direction::UP=>self.top.clone(),
	    Direction::DOWN=>self.bottom.clone(),
	    Direction::NORTH=>self.front.clone(),
	    Direction::SOUTH=>self.back.clone(),
	    Direction::WEST=>self.left.clone(),
	    Direction::EAST=>self.right.clone(),
	}
    }
}
/// 一个方块注册项，管理游戏中一个方块的一些全局资源。
pub struct BlockDefinition {
    pub id:Identifier,
    pub texture:BlockTexture,
    pub block:Arc<Box<dyn BlockLike>>
}
impl BlockDefinition {
    pub fn new(id:Identifier, block_texture:BlockTexture, block:Box<dyn BlockLike>) -> Self {
	Self { texture:block_texture, id, block: Arc::new(block) }
    }

}
#[derive(Clone,Debug)]
pub struct ReregistrationError{
    reregistered_content:String
}
impl ReregistrationError {
    pub fn new(reregistered_content:&str) -> Self {
	Self { reregistered_content: reregistered_content.to_string()  }
    }

}
impl Display for ReregistrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("Re-registration of {}",self.reregistered_content))
    }
}
impl Error for ReregistrationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }

    //fn provide<'a>(&'a self, request: &mut std::error::Request<'a>) {}
}
/// 方块注册表
pub struct BlockRegistry {
    definitions:Vec<BlockDefinition>
}
impl BlockRegistry {
    pub fn new() -> Self {
	Self { definitions: Vec::new() }
    }
    pub fn register(&mut self, id:Identifier, texture:BlockTexture, block:Box<dyn BlockLike>)->Result<(),Box<dyn std::error::Error>> {
        if self.definitions.iter().any(|b| b.id==id) {
            return Err(Box::new(ReregistrationError::new("Block definition")));
        }
        self.definitions.push(BlockDefinition::new(id, texture, block));
        Ok(())
    }
    pub fn get_definition(&self, id:Identifier)->Option<&BlockDefinition>{
	self.definitions.iter().find(|d| d.id==id)
    }
}
pub fn register_blocks(block_registry:&mut BlockRegistry){
    block_registry
        .register(
            Identifier::new("air"),
            BlockTexture::simple(Identifier::new("air")),
            Box::new(Air)
        )
        .unwrap();
    block_registry
        .register(
            Identifier::new("dirt"),
            BlockTexture::simple(Identifier::new("dirt")),
            Box::new(Dirt)
        )
        .unwrap();
    block_registry
        .register(
            Identifier::new("stone"),
            BlockTexture::simple(Identifier::new("stone")),
            Box::new(Stone)
        )
        .unwrap();
    block_registry
        .register(
            Identifier::new("grass_block"),
            BlockTexture::pillar(Identifier::new("grass_block_top"),Identifier::new("dirt"),Identifier::new("grass_block_side")),
            Box::new(GrassBlock)
        )
        .unwrap();
}
