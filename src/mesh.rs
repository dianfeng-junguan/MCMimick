use std::ops::Sub;
use std::time::Instant;

use rand::rand_core::block;

use crate::entity::Transform;
use crate::mathutil::{BasicVectorOperations, Vector2f, Vector2i, Vector3f, make_vec2i};
use crate::player::Player;
use crate::registry::BlockRegistry;
use crate::rendering::RenderSettings;
use crate::resource::TextureManager;
use crate::utils::{self, BlockPos, Direction, Identifier};
use crate::world::{BlockState, CHUNK_HEIGHT, CHUNK_LENGTH, CHUNK_WIDTH, Chunk, World};

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub normal: [f32; 3],
    pub texture_index: i32,
}
impl Vertex {
    pub fn new(
        x: f32,
        y: f32,
        z: f32,
        color: [f32; 4],
        uv: [f32; 2],
        normal: [f32; 3],
        texture_index: i32,
    ) -> Self {
        Self {
            position: [x, y, z],
            color,
            uv,
            normal,
            texture_index,
        }
    }
}
implement_vertex!(Vertex, position, color, uv, normal, texture_index);

#[derive(Clone, Debug)]
pub struct ChunkMesh {
    position: Vector2i,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,

    /// 每一个vertex对应一个材质标号，对应block_texture_plate的索引。
    texture_list: Vec<usize>,
}
impl ChunkMesh {
    pub fn new(position: Vector2i) -> Self {
        Self {
            position,
            vertices: Vec::new(),
            indices: Vec::new(),
            texture_list: Vec::new(),
        }
    }
	pub fn get_position(&self)->Vector2i {
		self.position.clone()
	}
	pub fn get_verts(&self)->&Vec<Vertex>{
		&self.vertices
	}
	pub fn get_indices(&self)->&Vec<u16>{
		&self.indices
	}
	pub fn get_texture_indices(&self)->&Vec<usize> {
		&self.texture_list
	}
    pub fn build_chunk_mesh(
        &mut self,
        world: &World,
        texture_manager: &TextureManager,
        block_registry: &BlockRegistry,
    ) {
        let mut verts = Vec::<Vertex>::new();

        let mut indices = Vec::<u16>::new();
        self.texture_list.clear();
        for x in 0..CHUNK_WIDTH {
            for y in 0..CHUNK_HEIGHT {
                for z in 0..CHUNK_LENGTH {
                    let blockpos = BlockPos::new(
                        x + self.position.get_x() * CHUNK_WIDTH,
                        y,
                        z + self.position.get_y() * CHUNK_LENGTH,
                    );
                    let block = world
                        .get_block(blockpos.get_x(), blockpos.get_y(), blockpos.get_z())
                        .unwrap();
                    if block == BlockState::AIR {
                        continue;
                    }

                    for d in utils::get_directions() {
                        let neighborpos = blockpos.offset(d);
                        if world
                            .get_block(
                                neighborpos.get_x(),
                                neighborpos.get_y(),
                                neighborpos.get_z(),
                            )
                            .map_or(false, |blks| blks == BlockState::AIR)
                        {
                            // air, draw the face
                            let (face, inds) = get_face_vertex(d);
                            let block_def = block_registry.get_definition(block.get_id()).unwrap();
                            let face_texture = block_def.texture.get_face_texture(d);
                            let texture_index =
                                texture_manager.get_texture_index(face_texture).unwrap();
                            let face: Vec<Vertex> = face
                                .into_iter()
                                .map(|mut vert| {
                                    vert.position[0] += (x) as f32;
                                    vert.position[1] += (y) as f32;
                                    vert.position[2] += (z) as f32;
                                    vert.texture_index = texture_index as i32;
                                    vert
                                })
                                .collect();
                            self.texture_list.extend(vec![texture_index; face.len()]);
                            indices.extend(
                                inds.into_iter()
                                    .map(|e| e + verts.len() as u16)
                                    .collect::<Vec<u16>>(),
                            );
                            verts.extend(face.into_iter());
                        }
                    }
                }
            }
        }
        self.vertices = verts;
        self.indices = indices;
    }
}
struct BlockTexturePlate {
    block_texture_plate: Vec<Identifier>,
}
impl BlockTexturePlate {
    pub fn new() -> Self {
        Self {
            block_texture_plate: Vec::new(),
        }
    }
    pub fn add_texture(&mut self, id: Identifier) {
        self.block_texture_plate.push(id);
    }
    pub fn get_texture(&self, index: usize) -> Option<&Identifier> {
        self.block_texture_plate.get(index)
    }
    pub fn get_texture_index(&self, id: Identifier) -> Option<usize> {
        self.block_texture_plate
            .iter()
            .enumerate()
            .find(|(_, t)| t.eq(&&id))
            .map(|(i, _)| i)
    }
}

pub struct WorldMesh {
    mesh: Vec<ChunkMesh>,
    block_texture_plate: BlockTexturePlate,
	last_center_pos_when_building_mesh:Vector2f,
}
impl WorldMesh {
    pub fn new() -> Self {
        Self {
            mesh: Vec::new(),
            block_texture_plate: BlockTexturePlate::new(),
            last_center_pos_when_building_mesh: Vector2f::new(0.0, 0.0),
        }
    }
    pub fn add_chunk(&mut self, pos: Vector2i) {
        self.mesh.push(ChunkMesh {
            position: pos,
            vertices: Vec::new(),
            indices: Vec::new(),
            texture_list: Vec::new(),
        });
    }
    fn append_chunk(&mut self, chunk: ChunkMesh) {
        self.mesh.push(chunk);
    }
	pub fn get_mesh(&mut self, world: &mut World, player: &Player, texture_manager: &TextureManager, block_registry: &BlockRegistry, render_settings:&RenderSettings) -> &Vec<ChunkMesh> {
		// 获取时更新
		let player_pos_2d=Vector2f::new(player.get_position().get_x(), player.get_position().get_z());
		if world.has_dirty_chunks(){
			let time_stamp=Instant::now();
			self.build_mesh(world, player, texture_manager, block_registry, render_settings);
			println!("build_mesh used time {} ms",Instant::now().duration_since(time_stamp).as_millis());
		}else if player_pos_2d.distance_to(&self.last_center_pos_when_building_mesh)>(render_settings.vision_distance*CHUNK_WIDTH) as f32/4.0 {
			let time_stamp=Instant::now();
			self.build_mesh(world, player, texture_manager, block_registry, render_settings);
			println!("build_mesh used time {} ms",Instant::now().duration_since(time_stamp).as_millis());
			let px=player_pos_2d.get_x();
			let py=player_pos_2d.get_y();
			// 变成所在区块的中心
			self.last_center_pos_when_building_mesh=Vector2f::new(px-px.rem_euclid(CHUNK_WIDTH as f32)+CHUNK_WIDTH as f32/2.0, py-py.rem_euclid(CHUNK_LENGTH as f32)+CHUNK_WIDTH as f32/2.0);
		}
		&self.mesh
	}
    pub fn build_mesh(
        &mut self,
        world: &mut World,
        player: &Player,
        texture_manager: &TextureManager,
        block_registry: &BlockRegistry,
		render_settings:&RenderSettings
    ){
		// 在玩家设定距离之外不再构建
		let playerpos=player.get_position();
		let playerpos=Vector2f::new(playerpos.get_x(), playerpos.get_z());
		let vision_distance=render_settings.vision_distance;
		// 去除已经超出视线范围的mesh
		{
			let mut i=0;
			while i<self.mesh.len() {
				let chunk_center_pos:Vector2f={
					let mut c:Vector2f=self.mesh.get_mut(i).unwrap().position.clone().into();
					c.set_x(c.get_x()*CHUNK_WIDTH as f32);
					c.set_y(c.get_y()*CHUNK_LENGTH as f32);
					c+=Vector2f::new((CHUNK_WIDTH/2) as f32, (CHUNK_LENGTH/2) as f32);
					c
				};
				if chunk_center_pos.distance_to(&playerpos) > (vision_distance*CHUNK_WIDTH) as f32{
					self.mesh.remove(i);
				}else {
					i+=1;
				}
			}
		}
		let dirty_chunks=world.get_dirty_chunks();
		// 刷新dirty chunk 以及 添加新chunk
		for x in -vision_distance..=vision_distance {
			for z in -vision_distance..=vision_distance {
				let chunk_pos=Vector2i::new(x, z);
				let chunk_center_pos:Vector2f={
					let mut c:Vector2f=chunk_pos.clone().into();
					c.set_x(c.get_x()*CHUNK_WIDTH as f32);
					c.set_y(c.get_y()*CHUNK_LENGTH as f32);
					c+=Vector2f::new((CHUNK_WIDTH/2) as f32, (CHUNK_LENGTH/2) as f32);
					c
				};
				if chunk_center_pos.distance_to(&playerpos)>(vision_distance*CHUNK_WIDTH) as f32 {
					continue;
				}
				if let Some(m)=self.mesh.iter_mut().find(|m| m.position==chunk_pos){
					// 有
					if dirty_chunks.iter().find(|&v| v.clone()==chunk_pos).is_some() {
						// dirty, 需要构建	
						m.build_chunk_mesh(world, texture_manager, block_registry)
					}
				}else{
					// 没有，需要创建mesh
					let mut newmesh = ChunkMesh::new(chunk_pos.clone());
					newmesh.build_chunk_mesh(world, texture_manager, block_registry);
					self.mesh.push(newmesh);
				}
			}
		}
    }
}

pub fn get_face_vertex(direction: Direction) -> (Vec<Vertex>, Vec<u16>) {
    let (verts, inds) = match direction {
        Direction::NORTH => (
            vec![
                Vertex::new(
                    -0.5,
                    -0.5,
                    0.5,
                    [1., 1., 1., 1.],
                    [0., 0.],
                    [0.0, 0.0, 1.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    -0.5,
                    0.5,
                    [1., 1., 1., 1.],
                    [1., 0.],
                    [0.0, 0.0, 1.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    0.5,
                    0.5,
                    [1., 1., 1., 1.],
                    [1., 1.],
                    [0.0, 0.0, 1.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    0.5,
                    0.5,
                    [1., 1., 1., 1.],
                    [0., 1.],
                    [0.0, 0.0, 1.0],
                    0,
                ),
            ],
            vec![0, 1, 2, 2, 3, 0],
        ),
        Direction::SOUTH => (
            vec![
                Vertex::new(
                    -0.5,
                    -0.5,
                    -0.5,
                    [1., 0., 0., 1.],
                    [0., 0.],
                    [0.0, 0.0, -1.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    -0.5,
                    -0.5,
                    [0., 1., 0., 1.],
                    [1., 0.],
                    [0.0, 0.0, -1.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    0.5,
                    -0.5,
                    [0., 0., 1., 1.],
                    [1., 1.],
                    [0.0, 0.0, -1.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    0.5,
                    -0.5,
                    [1., 1., 0., 1.],
                    [0., 1.],
                    [0.0, 0.0, -1.0],
                    0,
                ),
            ],
            vec![2, 1, 0, 0, 3, 2],
        ),
        Direction::WEST => (
            vec![
                Vertex::new(
                    -0.5,
                    -0.5,
                    -0.5,
                    [1., 0., 0., 1.],
                    [0., 0.],
                    [-1.0, 0.0, 0.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    0.5,
                    -0.5,
                    [0., 1., 0., 1.],
                    [1., 0.],
                    [-1.0, 0.0, 0.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    0.5,
                    0.5,
                    [0., 0., 1., 1.],
                    [1., 1.],
                    [-1.0, 0.0, 0.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    -0.5,
                    0.5,
                    [1., 1., 0., 1.],
                    [0., 1.],
                    [-1.0, 0.0, 0.0],
                    0,
                ),
            ],
            vec![2, 1, 0, 0, 3, 2],
        ),
        Direction::EAST => (
            vec![
                Vertex::new(
                    0.5,
                    -0.5,
                    -0.5,
                    [1., 0., 0., 1.],
                    [0., 0.],
                    [1.0, 0.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    0.5,
                    -0.5,
                    [0., 1., 0., 1.],
                    [1., 0.],
                    [1.0, 0.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    0.5,
                    0.5,
                    [0., 0., 1., 1.],
                    [1., 1.],
                    [1.0, 0.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    -0.5,
                    0.5,
                    [1., 1., 0., 1.],
                    [0., 1.],
                    [1.0, 0.0, 0.0],
                    0,
                ),
            ],
            vec![0, 1, 2, 2, 3, 0],
        ),
        Direction::UP => (
            vec![
                Vertex::new(
                    -0.5,
                    0.5,
                    -0.5,
                    [1., 0., 0., 1.],
                    [0., 0.],
                    [0.0, 1.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    0.5,
                    -0.5,
                    [0., 1., 0., 1.],
                    [1., 0.],
                    [0.0, 1.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    0.5,
                    0.5,
                    [0., 0., 1., 1.],
                    [1., 1.],
                    [0.0, 1.0, 0.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    0.5,
                    0.5,
                    [1., 1., 0., 1.],
                    [0., 1.],
                    [0.0, 1.0, 0.0],
                    0,
                ),
            ],
            vec![2, 1, 0, 0, 3, 2],
        ),
        Direction::DOWN => (
            vec![
                Vertex::new(
                    -0.5,
                    -0.5,
                    -0.5,
                    [1., 0., 0., 1.],
                    [0., 0.],
                    [0.0, -1.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    -0.5,
                    -0.5,
                    [0., 1., 0., 1.],
                    [1., 0.],
                    [0.0, -1.0, 0.0],
                    0,
                ),
                Vertex::new(
                    0.5,
                    -0.5,
                    0.5,
                    [0., 0., 1., 1.],
                    [1., 1.],
                    [0.0, -1.0, 0.0],
                    0,
                ),
                Vertex::new(
                    -0.5,
                    -0.5,
                    0.5,
                    [1., 1., 0., 1.],
                    [0., 1.],
                    [0.0, -1.0, 0.0],
                    0,
                ),
            ],
            vec![0, 1, 2, 2, 3, 0],
        ),
        _ => (vec![], vec![]),
    };
    (verts, inds)
}
