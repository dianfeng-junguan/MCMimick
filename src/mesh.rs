use crate::mathutil::{Vector2i,make_vec2i};
use crate::world::{Blocks, CHUNK_HEIGHT, CHUNK_LENGTH, CHUNK_WIDTH, Chunk, World};
use crate::utils::{self, BlockPos, Direction};

#[derive(Clone, Copy, Debug)]
pub struct Vertex{
    pub position: [f32; 3],
    pub color: [f32;4],
    pub uv: [f32;2],
}
impl Vertex {
    pub fn new(x:f32,y:f32,z:f32,color:[f32;4],uv:[f32;2]) -> Self {
        Self { position: [x, y, z], color, uv }
    }
}
implement_vertex!(Vertex, position, color, uv);
#[derive(Clone, Debug)]
struct ChunkMesh{
    position:Vector2i,
    vertices:Vec<Vertex>,
    indices:Vec<u16>,
    dirty:bool
}
impl ChunkMesh {
    pub fn new(position:Vector2i) -> Self {
	Self {
	    position,
	    vertices: Vec::new(),
	    indices: Vec::new(),
	    dirty: false,
	}
    }

    pub fn build_chunk_mesh(&mut self, world:&World){
	if !self.dirty {
	    return;
	}
	self.dirty=false;
	let mut verts=Vec::<Vertex>::new();
	
	let mut indices=Vec::<u16>::new();                
	for x in  0..CHUNK_WIDTH{
	    for y in 0..CHUNK_HEIGHT{
		for z in 0..CHUNK_LENGTH{
		    let block=world.get_block(x, y, z).unwrap();
		    for d in utils::get_directions(){
			let neighborpos=BlockPos::new(x, y, z).offset(d);
			if world.get_block(neighborpos.getX(), neighborpos.getY(), neighborpos.getZ()).map_or(false, |blks| blks==Blocks::AIR){
			    // air, draw the face
			    let face:Vec<Vertex>=get_face_vertex(d).into_iter().map(|mut vert|{
				vert.position[0]+=(x) as f32;
				vert.position[1]+=(y) as f32;
				vert.position[2]+=(z) as f32;
				vert
			    }).collect();
			    indices.extend([0,1,2,2,3,0].into_iter().map(|e| e+verts.len() as u16).collect::<Vec<u16>>());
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
pub struct WorldMesh{
    pub mesh:Vec<ChunkMesh>,
    
}
impl WorldMesh {
    pub fn new() -> Self {
	Self { mesh:Vec::new() }
    }
    pub fn add_chunk(&mut self,pos:Vector2i){
	self.mesh.push(ChunkMesh{
	    position: pos,
	    vertices: Vec::new(),
	    indices: Vec::new(),
	    dirty: false,
	});
    }
    pub fn append_chunk(&mut self,chunk:ChunkMesh){
	self.mesh.push(chunk);
    }
    pub fn build_mesh(&mut self,world:&mut World)->(Vec<Vertex>,Vec<u16>){
	let mut verts=Vec::new();
	let mut inds=Vec::new();
	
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
	    chunk.build_chunk_mesh(world);
	}
	for chunk in self.mesh.iter() {
	    verts.extend(chunk.vertices.iter());
	    inds.extend(chunk.indices.iter());
	}
	(verts,inds)
    }
    pub fn mark_dirty(&mut self, chunk_pos:Vector2i){
	for chunk in self.mesh.iter_mut() {
	    if chunk.position==chunk_pos {
		chunk.dirty=true;
		break;
	    }
	}
    }
}

pub fn get_face_vertex(direction:Direction)->Vec<Vertex>{
    match direction {
	Direction::NORTH=>{
	    return vec![
                Vertex::new(-0.5, -0.5, 0.5, [1., 1., 1., 1.], [0., 0.]),
                Vertex::new(0.5, -0.5, 0.5,  [1., 1., 1., 1.], [1., 0.]),
                Vertex::new(0.5, 0.5, 0.5,   [1., 1., 1., 1.], [1., 1.]),
                Vertex::new(-0.5, 0.5, 0.5,  [1., 1., 1., 1.], [0., 1.]),
            ];
	},
	Direction::SOUTH=>{
	    return vec![
                Vertex::new(-0.5, -0.5, -0.5, [1., 0., 0., 1.], [0., 0.]),
                Vertex::new(0.5, -0.5, -0.5,  [0., 1., 0., 1.], [1., 0.]),
                Vertex::new(0.5, 0.5, -0.5,   [0., 0., 1., 1.], [1., 1.]),
                Vertex::new(-0.5, 0.5, -0.5,  [1., 1., 0., 1.], [0., 1.]),
            ];
	},
	Direction::WEST=>{
	    return vec![
                Vertex::new(-0.5,-0.5, -0.5,  [1., 0., 0., 1.], [0., 0.]),
                Vertex::new(-0.5, 0.5, -0.5,  [0., 1., 0., 1.], [1., 0.]),
                Vertex::new(-0.5, 0.5,  0.5 , [0., 0., 1., 1.], [1., 1.]),
                Vertex::new(-0.5,-0.5,  0.5 , [1., 1., 0., 1.], [0., 1.]),
            ];
	},
	Direction::EAST=>{
	    return vec![
                Vertex::new(0.5, -0.5, -0.5,[1., 0., 0., 1.], [0., 0.]),
                Vertex::new(0.5, 0.5, -0.5 ,[0., 1., 0., 1.], [1., 0.]),
                Vertex::new(0.5, 0.5, 0.5  ,[0., 0., 1., 1.], [1., 1.]),
                Vertex::new(0.5, -0.5, 0.5 ,[1., 1., 0., 1.], [0., 1.]),
            ];
	},
	Direction::UP=>{
	    return vec![
                Vertex::new(-0.5,0.5,-0.5,[1., 0., 0., 1.], [0., 0.]),
                Vertex::new(0.5, 0.5,-0.5 ,[0., 1., 0., 1.], [1., 0.]),
                Vertex::new(0.5, 0.5, 0.5  ,[0., 0., 1., 1.], [1., 1.]),
                Vertex::new(-0.5,0.5, 0.5 ,[1., 1., 0., 1.], [0., 1.]),
            ];
	},
	Direction::DOWN=>{
	    return vec![
                Vertex::new(-0.5,-0.5,  -0.5,[1., 0., 0., 1.], [0., 0.]),
                Vertex::new(0.5, -0.5, -0.5 ,[0., 1., 0., 1.], [1., 0.]),
                Vertex::new(0.5, -0.5, 0.5  ,[0., 0., 1., 1.], [1., 1.]),
                Vertex::new(-0.5,-0.5,  0.5 ,[1., 1., 0., 1.], [0., 1.]),
            ];
	},
	_=>{
	    return vec![];
	}
    }

}
