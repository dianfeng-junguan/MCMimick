use std::{collections::BTreeMap, time::Instant};

use crate::{
    mathutil::{BasicVectorOperations, Raycast, ScalarMultiplyDiv, Vector2f, Vector2i, Vector3f, Vector3i}, noise::perlin_noise_2d, player::RaycastHitResult, utils::Identifier,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlockState {
    AIR,
    DIRT,
    STONE,
    GRASS_BLOCK
}
impl BlockState {
    pub fn get_id(&self) -> Identifier {
        match self {
            BlockState::DIRT => Identifier::new("dirt"),
            BlockState::STONE => Identifier::new("stone"),
            BlockState::AIR => Identifier::new("air"),
            BlockState::GRASS_BLOCK => Identifier::new("grass_block")
        }
    }
}
pub const CHUNK_WIDTH: i32 = 16;
pub const CHUNK_HEIGHT: i32 = 256;
pub const CHUNK_LENGTH: i32 = 16;
#[derive(Clone)]
pub struct Chunk {
    pub x: i32,
    pub z: i32,
    blocks: [[[BlockState; CHUNK_LENGTH as usize]; CHUNK_HEIGHT as usize]; CHUNK_WIDTH as usize],
    height_map:[[i32;CHUNK_LENGTH as usize];CHUNK_WIDTH as usize],
}
impl Chunk {
    pub fn new(x: i32, z: i32) -> Self {
        Self {
            x,
            z,
            blocks: [[[BlockState::AIR; CHUNK_WIDTH as usize]; CHUNK_HEIGHT as usize];
                CHUNK_LENGTH as usize],
            height_map: [[0;CHUNK_LENGTH as usize];CHUNK_WIDTH as usize],
        }
    }
    pub fn get_block(&self, x:i32, y:i32, z:i32)->Option<BlockState>{
        if x<0||y<0||z<0||x>=CHUNK_WIDTH||y>=CHUNK_HEIGHT||z>=CHUNK_LENGTH {
            return None;
        }
        Some(self.blocks[x as usize][y as usize][z as usize])
    }
    pub fn get_height(&self, x: i32, z: i32)->i32{
        self.height_map[x as usize][z as usize]
    }
    pub fn generate(&mut self) {
        // 转换成柏林噪声网格内坐标

        for x in 0..16 {
            for z in 0..16 {
                let noise_x = (self.x * CHUNK_WIDTH + x) as f32 / CHUNK_WIDTH as f32;
                let noise_z = (self.z * CHUNK_LENGTH + z) as f32 / CHUNK_LENGTH as f32;
                let height = perlin_noise_2d(noise_x, noise_z) * 10.0 + 5.0;
                let height = height.round() as usize;
                self.height_map[x as usize][z as usize] = height as i32;
                for y in 0..height {
                    if y == height - 1 {
                        self.blocks[x as usize][y][z as usize] = BlockState::GRASS_BLOCK;
                    } else {
                        self.blocks[x as usize][y][z as usize] = BlockState::STONE;
                    }
                }
            }
        }
    }
}
pub struct World {
    pub chunks: BTreeMap<(i32, i32), Chunk>,
    pub dirty_chunks: Vec<Vector2i>,
}
impl World {
    pub fn new() -> Self {
        Self {
            chunks: BTreeMap::new(),
            dirty_chunks: Vec::new(),
        }
    }
    pub fn calc_raycast(&self, ray:&Raycast)->Option<RaycastHitResult>{
        let step = 1e-2;
        for i in 0..(ray.max_distance/step) as i32{
            let at = ray.start.clone() + ray.direction.multiply(i as f32*step);
            let blockpos = Vector3i::new(at.get_x().floor() as i32, at.get_y().floor() as i32, at.get_z().floor() as i32);
            if self.get_block(blockpos.get_x(), blockpos.get_y(), blockpos.get_z()).unwrap_or(BlockState::AIR) !=BlockState::AIR {
                return Some(RaycastHitResult { position: at, block_pos: blockpos });
            }            
        }
        None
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
        self.chunks.get(&(chunk_x, chunk_z)).map_or_else(
            || None,
            |chunk| Some(chunk.blocks[local_x][local_y][local_z]),
        )
    }
    pub fn get_height(&self, x:i32, z:i32)->Option<i32>{
        let chunk_x = x.div_euclid(16);
        let chunk_z = z.div_euclid(16);
        let local_x = x.rem_euclid(16);
        let local_z = z.rem_euclid(16);
        
        let Some(chunk)=self.chunks
        .get(&(chunk_x, chunk_z))else{
            return None;
        };
        Some(chunk.get_height(local_x, local_z))
    }
    pub fn get_chunk(&self, chunk_x: i32, chunk_z: i32) -> Option<&Chunk> {
        self.chunks.get(&(chunk_x, chunk_z))
    }
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: BlockState) {
        let chunk_x = x.div_euclid(16);
        let chunk_z = z.div_euclid(16);
        let local_x = x.rem_euclid(16) as usize;
        let local_z = z.rem_euclid(16) as usize;
        let local_y = y as usize;
        {
            let chunk=self.chunks
            .entry((chunk_x, chunk_z))
            .or_insert_with(|| {
                let mut chunk = Chunk::new(chunk_x, chunk_z);
                chunk.generate();
                chunk
            });
            chunk.blocks[local_x][local_y][local_z] = block;
            chunk.height_map[local_x][local_z]=chunk.height_map[local_x][local_z].max(y);
        }
        self.dirty_chunks.push(Vector2i::new(chunk_x, chunk_z));
        // 更新相邻区块
        if local_x == 0 {
            self.dirty_chunks.push(Vector2i::new(chunk_x-1, chunk_z));
        }else if local_x == 15 {
            self.dirty_chunks.push(Vector2i::new(chunk_x+1, chunk_z));
        }
        if local_z == 0 {
            self.dirty_chunks.push(Vector2i::new(chunk_x, chunk_z-1));
        }else if local_z == 15 {
            self.dirty_chunks.push(Vector2i::new(chunk_x, chunk_z+1));
        }
    }
    pub fn get_dirty_chunks(&mut self) -> Vec<Vector2i> {
        self.dirty_chunks
            .drain(0..self.dirty_chunks.len())
            .collect()
    }
    pub fn has_dirty_chunks(&self) ->bool{
        self.dirty_chunks.len()>0
    }
    pub fn init_genereate(&mut self) {
        let init_generate_range = 3;
        for x in -init_generate_range..=init_generate_range {
            for z in -init_generate_range..=init_generate_range {
                //  防止已经被调用过
                self.chunks.entry((x, z)).or_insert_with(|| {
                    let mut chunk = Chunk::new(x, z);
                    chunk.generate();
                    chunk
                });
                self.dirty_chunks.push(Vector2i::new(x, z));
            }
        }
    }
    pub fn generate_around(&mut self, pos_in_chunk:Vector2i, distance_in_chunk:i32){
        let mut gen_chunk_num=0;
        for x in -distance_in_chunk+pos_in_chunk.get_x()..=distance_in_chunk+pos_in_chunk.get_x() {
            for z in -distance_in_chunk+pos_in_chunk.get_y()..=distance_in_chunk+pos_in_chunk.get_y() {
                if pos_in_chunk.distance_to(&Vector2i::new(x, z))>distance_in_chunk as f32 {
                    continue;
                }
                self.chunks.entry((x,z)).or_insert_with(|| {
                    let mut chunk=Chunk::new(x, z);
                    chunk.generate();
                    gen_chunk_num+=1;
                    self.dirty_chunks.push(Vector2i::new(x, z));
                    chunk
                });
            }
        }
    }
}
