use std::collections::BTreeMap;

use crate::{mathutil::{ScalarMultiplyDiv, Vector2i, Vector3f, make_vec2i}, noise::perlin_noise_2d, utils::Identifier};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlockState {
    AIR,
    DIRT,
    STONE,
}
impl BlockState {
    pub fn get_id(&self)->Identifier{
	match self {
	    BlockState::DIRT=>Identifier::new("dirt"),
	    BlockState::STONE=>Identifier::new("stone"),
	    BlockState::AIR=>Identifier::new("air"),
	}
    }
}
pub const CHUNK_WIDTH:i32=16;
pub const CHUNK_HEIGHT:i32=256;
pub const CHUNK_LENGTH:i32=16;
#[derive(Clone)]
pub struct Chunk{
    pub x: i32,
    pub z: i32,
    blocks: [[[BlockState;CHUNK_WIDTH as usize];CHUNK_HEIGHT as usize];CHUNK_LENGTH as usize],
}
impl Chunk {
    pub fn new(x: i32, z: i32) -> Self {
        Self {
            x,
            z,
            blocks: [[[BlockState::AIR; CHUNK_WIDTH as usize]; CHUNK_HEIGHT as usize]; CHUNK_LENGTH as usize],
        }
    }
    pub fn generate(&mut self) {
        // 转换成柏林噪声网格内坐标

        for x in 0..16 {
            for z in 0..16 {
                let noise_x=(self.x*CHUNK_WIDTH+x) as f32/CHUNK_WIDTH as f32;
                let noise_z=(self.z*CHUNK_LENGTH+z) as f32/CHUNK_LENGTH as f32;
                let height = perlin_noise_2d(noise_x, noise_z)*10.0+5.0;
                let height=height.round() as usize;
                for y in 0..height {
                    if y == height-1 {
                        self.blocks[x as usize][y][z as usize] = BlockState::DIRT;
                    }else {
                        self.blocks[x as usize][y][z as usize] = BlockState::STONE;
                    }
                }
            }
        }
    }
}
pub struct World{
    pub chunks: BTreeMap<(i32, i32), Chunk>,
    pub dirty_chunks:Vec<Vector2i>
}
impl World {
    pub fn new() -> Self {
        Self {
            chunks: BTreeMap::new(),
            dirty_chunks: Vec::new(),
        }
    }
    pub fn get_block(&self, x: i32, y: i32, z: i32) -> Option<BlockState> {
        let chunk_x = x.div_euclid(16);
        let chunk_z = z.div_euclid(16);
        let local_x = x.rem_euclid(16) as usize;
        let local_z = z.rem_euclid(16) as usize;
        let local_y = y as usize;
        if local_y >= 256 {
            return None;
        }
        self.chunks.get(&(chunk_x, chunk_z)).map_or_else(|| {
            let mut chunk=Chunk::new(chunk_x, chunk_z);
            chunk.generate();
            Some(chunk.blocks[local_x][local_y][local_z])
        },|chunk| Some(chunk.blocks[local_x][local_y][local_z]))
    }
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: BlockState) {
        let chunk_x = x.div_euclid(16);
        let chunk_z = z.div_euclid(16);
        let local_x = x.rem_euclid(16) as usize;
        let local_z = z.rem_euclid(16) as usize;
        let local_y = y as usize;
        self.chunks.entry((chunk_x, chunk_z)).or_insert_with(|| {
            let mut chunk=Chunk::new(chunk_x, chunk_z);
            chunk.generate();
            chunk
        }).blocks[local_x][local_y][local_z] = block;
	self.dirty_chunks.push(make_vec2i(chunk_x, chunk_z));
    }
    pub fn get_dirty_chunks(&mut self)->Vec<Vector2i>{
	self.dirty_chunks.drain(0..self.dirty_chunks.len()).collect()
    }
    pub fn init_genereate(&mut self){
        for x in -1..2 {
            for z in -1..2 {
                //  防止已经被调用过
                self.chunks.entry((x,z)).or_insert_with(|| {
                    let mut chunk=Chunk::new(x, z);
                    chunk.generate();
                    chunk
                });
		        self.dirty_chunks.push(Vector2i::new(x, z));
            }
        }
    }
    pub fn generate_chunks_around(&mut self, player_pos:Vector3f){
        let player_chunk_pos=Vector3f::new(player_pos.x/CHUNK_WIDTH as f32, player_pos.y, player_pos.z/CHUNK_LENGTH as f32);
        for x in -2..3 {
            for z in -2..3 {
                //  防止已经被调用过
                self.chunks.entry((x+player_chunk_pos.x as i32,z+player_chunk_pos.z as i32)).or_insert_with(|| {
                    let mut chunk=Chunk::new(x, z);
                    chunk.generate();
		            self.dirty_chunks.push(Vector2i::new(x, z));
                    chunk
                });
            }
        }
    }
}
