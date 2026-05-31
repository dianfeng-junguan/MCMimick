use std::ops::Sub;

use rand::rand_core::block;

use crate::mathutil::{Vector2i, Vector3f, make_vec2i};
use crate::player::Player;
use crate::registry::BlockRegistry;
use crate::resource::TextureManager;
use crate::world::{BlockState, CHUNK_HEIGHT, CHUNK_LENGTH, CHUNK_WIDTH, Chunk, World};
use crate::utils::{self, BlockPos, Direction, Identifier};

#[derive(Clone, Copy, Debug)]
pub struct Vertex{
    pub position: [f32; 3],
    pub color: [f32;4],
    pub uv: [f32;2],
    pub normal:[f32;3],
    pub texture_index:i32,
}
impl Vertex {
    pub fn new(x:f32,y:f32,z:f32,color:[f32;4],uv:[f32;2],normal:[f32;3],texture_index:i32) -> Self {
        Self { position: [x, y, z], color, uv, normal, texture_index }
    }
}
implement_vertex!(Vertex, position, color, uv, normal,texture_index);

#[derive(Clone, Debug)]
struct ChunkMesh{
    position:Vector2i,
    vertices:Vec<Vertex>,
    indices:Vec<u16>,
    
    /// 每一个vertex对应一个材质标号，对应block_texture_plate的索引。
    texture_list:Vec<usize>
}
impl ChunkMesh {
    pub fn new(position:Vector2i) -> Self {
	Self {
	    position,
	    vertices: Vec::new(),
	    indices: Vec::new(),
	    texture_list: Vec::new(),
	}
    }

    pub fn build_chunk_mesh(&mut self, world:&World,texture_manager:&TextureManager,block_registry:&BlockRegistry){
	
	let mut verts=Vec::<Vertex>::new();
	
	let mut indices=Vec::<u16>::new();
	self.texture_list.clear();
	for x in  0..CHUNK_WIDTH{
	    for y in 0..CHUNK_HEIGHT{
		for z in 0..CHUNK_LENGTH{
			let blockpos=BlockPos::new(x+self.position.get_x()*CHUNK_WIDTH, y, z+self.position.get_y()*CHUNK_LENGTH);
		    let block=world.get_block(blockpos.get_x(), blockpos.get_y(), blockpos.get_z()).unwrap();
		    if block==BlockState::AIR {
			continue;
		    }
		    
		    for d in utils::get_directions(){
			let neighborpos=blockpos.offset(d);
			if world.get_block(neighborpos.get_x(), neighborpos.get_y(), neighborpos.get_z()).map_or(false, |blks| blks==BlockState::AIR){
			    // air, draw the face
			    let (face,inds)=get_face_vertex(d);
			    let block_def=block_registry.get_definition(block.get_id()).unwrap();
			    let face_texture=block_def.texture.get_face_texture(d);
			    let texture_index=texture_manager.get_texture_index(face_texture).unwrap();
			    let face:Vec<Vertex>=face.into_iter().map(|mut vert|{
				vert.position[0]+=(x) as f32;
				vert.position[1]+=(y) as f32;
				vert.position[2]+=(z) as f32;
				vert.texture_index=texture_index as i32;
				vert
			    }).collect();
			    self.texture_list.
				extend(vec![texture_index;face.len()]);
			    indices.extend(inds.into_iter().map(|e| e+verts.len() as u16).collect::<Vec<u16>>());
			    verts.extend(face.into_iter());
			}
		    }
		}
	    }
	}
	self.vertices=verts;
	self.indices=indices;
    }
}
struct BlockTexturePlate {
    block_texture_plate:Vec<Identifier>
}
impl BlockTexturePlate {
    pub fn new() -> Self {
	Self { block_texture_plate: Vec::new() }
    }
    pub fn add_texture(&mut self, id:Identifier){
	self.block_texture_plate.push(id);
    }
    pub fn get_texture(&self, index:usize)->Option<&Identifier>{
	self.block_texture_plate.get(index)
    }
    pub fn get_texture_index(&self, id:Identifier)->Option<usize> {
	self.block_texture_plate.iter().enumerate().find(|(_,t)| t.eq(&&id)).map(|(i,_)| i)
    }
}

pub struct WorldMesh{
    mesh:Vec<ChunkMesh>,
    block_texture_plate:BlockTexturePlate
}
impl WorldMesh {
    pub fn new() -> Self {
	Self { mesh:Vec::new(), block_texture_plate: BlockTexturePlate::new() }
    }
    pub fn add_chunk(&mut self,pos:Vector2i){
	self.mesh.push(ChunkMesh{
	    position: pos,
	    vertices: Vec::new(),
	    indices: Vec::new(),
	    texture_list: Vec::new(),
	    
	});
    }
    fn append_chunk(&mut self,chunk:ChunkMesh){
	self.mesh.push(chunk);
    }
    pub fn build_mesh(&mut self,world:&mut World, player:&Player, texture_manager:&TextureManager, block_registry:&BlockRegistry)->(Vec<Vertex>,Vec<u16>,Vec<usize>){
		let mut verts=Vec::new();
		let mut inds=Vec::new();
		let mut texture_ids=Vec::new();
		for chunkpos in world.get_dirty_chunks(){
			let chunk={
				if let Some(ch)=self.mesh.iter_mut().find(|c| c.position==chunkpos) {
					ch
				}else{
					let newmesh=ChunkMesh::new(chunkpos.clone());
					self.mesh.push(newmesh);
					self.mesh.iter_mut().find(|c| c.position==chunkpos).expect("chunk mesh still not found even after creating it")
					
				}
			};
			chunk.build_chunk_mesh(world,texture_manager,block_registry);
		}
		for chunk in self.mesh.iter() {
			let player_chunk_pos=Vector2i::new(player.position.x as i32 / CHUNK_WIDTH, player.position.z as i32 / CHUNK_LENGTH);
			let chunkpos=chunk.position.clone();
			if player_chunk_pos.distance_to(&chunkpos) > 1.5 {
				continue;
			}
			let chv=chunk.vertices.iter().map(|v| {
			let mut nv=v.clone();
			nv.position=[
				v.position[0]+(chunk.position[0]*CHUNK_WIDTH) as f32,
				v.position[1],
				v.position[2]+(chunk.position[1]*CHUNK_LENGTH) as f32
			];
			nv
			});
			let vlen=verts.len();
			let chi=chunk.indices.iter().map(|i| *i+vlen as u16);
			verts.extend(chv);
			inds.extend(chi);
			texture_ids.extend(chunk.texture_list.clone().into_iter());
		}
		(verts,inds,texture_ids)
    }

}

pub fn get_face_vertex(direction:Direction)->(Vec<Vertex>,Vec<u16>){
    let (verts,inds)=match direction {
	Direction::NORTH=>{
	    (vec![
                Vertex::new(-0.5, -0.5, 0.5, [1., 1., 1., 1.], [0., 0.],[0.0,0.0,1.0],0),
                Vertex::new(0.5, -0.5, 0.5,  [1., 1., 1., 1.], [1., 0.],[0.0,0.0,1.0],0),
                Vertex::new(0.5, 0.5, 0.5,   [1., 1., 1., 1.], [1., 1.],[0.0,0.0,1.0],0),
                Vertex::new(-0.5, 0.5, 0.5,  [1., 1., 1., 1.], [0., 1.],[0.0,0.0,1.0],0),
            ],vec![
		0,1,2,2,3,0
	    ])
	},
	Direction::SOUTH=>{
	    (vec![
                Vertex::new(-0.5, -0.5, -0.5, [1., 0., 0., 1.], [0., 0.],[0.0,0.0,-1.0],0),
                Vertex::new(0.5, -0.5, -0.5,  [0., 1., 0., 1.], [1., 0.],[0.0,0.0,-1.0],0),
                Vertex::new(0.5, 0.5, -0.5,   [0., 0., 1., 1.], [1., 1.],[0.0,0.0,-1.0],0),
                Vertex::new(-0.5, 0.5, -0.5,  [1., 1., 0., 1.], [0., 1.],[0.0,0.0,-1.0],0),
            ],vec![
		2,1,0,0,3,2
	    ])
	},
	Direction::WEST=>{
	    (vec![
                Vertex::new(-0.5,-0.5, -0.5,  [1., 0., 0., 1.], [0., 0.],[-1.0,0.0,0.0],0),
                Vertex::new(-0.5, 0.5, -0.5,  [0., 1., 0., 1.], [1., 0.],[-1.0,0.0,0.0],0),
                Vertex::new(-0.5, 0.5,  0.5 , [0., 0., 1., 1.], [1., 1.],[-1.0,0.0,0.0],0),
                Vertex::new(-0.5,-0.5,  0.5 , [1., 1., 0., 1.], [0., 1.],[-1.0,0.0,0.0],0),
            ],vec![
		2,1,0,0,3,2
	    ])
	},
	Direction::EAST=>{
	    (vec![
                Vertex::new(0.5, -0.5, -0.5,[1., 0., 0., 1.], [0., 0.],[1.0,0.0,0.0],0),
                Vertex::new(0.5, 0.5, -0.5 ,[0., 1., 0., 1.], [1., 0.],[1.0,0.0,0.0],0),
                Vertex::new(0.5, 0.5, 0.5  ,[0., 0., 1., 1.], [1., 1.],[1.0,0.0,0.0],0),
                Vertex::new(0.5, -0.5, 0.5 ,[1., 1., 0., 1.], [0., 1.],[1.0,0.0,0.0],0),
            ],vec![
		0,1,2,2,3,0
	    ])
	},
	Direction::UP=>{
	    (vec![
                Vertex::new(-0.5,0.5,-0.5,[1., 0., 0., 1.], [0., 0.],  [0.0,1.0,0.0],0),
                Vertex::new(0.5, 0.5,-0.5 ,[0., 1., 0., 1.], [1., 0.], [0.0,1.0,0.0],0),
                Vertex::new(0.5, 0.5, 0.5  ,[0., 0., 1., 1.], [1., 1.],[0.0,1.0,0.0],0),
                Vertex::new(-0.5,0.5, 0.5 ,[1., 1., 0., 1.], [0., 1.], [0.0,1.0,0.0],0),
            ],vec![
		2,1,0,0,3,2
	    ])
	},
	Direction::DOWN=>{
	    (vec![
                Vertex::new(-0.5,-0.5,  -0.5,[1., 0., 0., 1.], [0., 0.],[0.0,-1.0,0.0],0),
                Vertex::new(0.5, -0.5, -0.5 ,[0., 1., 0., 1.], [1., 0.],[0.0,-1.0,0.0],0),
                Vertex::new(0.5, -0.5, 0.5  ,[0., 0., 1., 1.], [1., 1.],[0.0,-1.0,0.0],0),
                Vertex::new(-0.5,-0.5,  0.5 ,[1., 1., 0., 1.], [0., 1.],[0.0,-1.0,0.0],0),
            ],vec![
		0,1,2,2,3,0
	    ])
	},
	_=>{
	    (vec![],vec![])
	}
    };
    (verts,inds)
}
