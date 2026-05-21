use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Blocks {
    AIR,
    DIRT,
    STONE,
}
#[derive(Clone)]
pub struct Chunk{
    pub x: i32,
    pub z: i32,
    blocks: [[[Blocks;16];256];16],
}
impl Chunk {
    pub fn new(x: i32, z: i32) -> Self {
        Self {
            x,
            z,
            blocks: [[[Blocks::AIR; 16]; 256]; 16],
        }
    }
    pub fn generate(&mut self) {
        for x in 0..16 {
            for z in 0..16 {
                for y in 0..256 {
                    if y < 2 {
                        self.blocks[x][y][z] = Blocks::STONE;
                    } else if y < 3 {
                        self.blocks[x][y][z] = Blocks::DIRT;
                    } else {
                        self.blocks[x][y][z] = Blocks::AIR;
                    }
                }
            }
        }
    }
}
pub struct World{
    pub chunks: BTreeMap<(i32, i32), Chunk>,
}
impl World {
    pub fn new() -> Self {
        Self {
            chunks: BTreeMap::new(),
        }
    }
    pub fn get_block(&self, x: i32, y: i32, z: i32) -> Option<Blocks> {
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
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: Blocks) {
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

            }
        }
    }
}
