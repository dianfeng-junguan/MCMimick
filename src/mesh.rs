use std::collections::HashMap;
use std::ops::Sub;
use std::time::Instant;

use rand::rand_core::block;

use crate::entity::Transform;
use crate::mathutil::{BasicVectorOperations, Vector2f, Vector2i, Vector3f};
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
    /// 对于渲染来说，是否需要重新上传数据
    dirty:bool
}
impl ChunkMesh {
    pub fn new(position: Vector2i) -> Self {
        Self {
            position,
            vertices: Vec::new(),
            indices: Vec::new(),
            texture_list: Vec::new(),
            dirty: false,
        }
    }
    pub fn mark_dirty(&mut self) {
        self.dirty=true;
    }
    pub fn clear_dirty(&mut self){
        self.dirty=false;
    }
    pub fn is_dirty(&self)->bool {
        self.dirty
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
		let chunk=world.get_chunk(self.get_position().get_x(), self.get_position().get_y()).unwrap();
        let mut verts = Vec::<Vertex>::new();

        let mut indices = Vec::<u16>::new();
        self.texture_list.clear();
        for x in 0..CHUNK_WIDTH {
			for z in 0..CHUNK_LENGTH {
            	for y in 0..=chunk.get_height(x, z) {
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

						let tempblkpos=BlockPos::new(x, y, z).offset(d);
						// 一个小优化：如果邻居方块在区块内，就直接获取这个区块获取方块。
						let neighbor_block=if tempblkpos.get_x()<0||tempblkpos.get_x()>=CHUNK_WIDTH||tempblkpos.get_z()<0||tempblkpos.get_z()>=CHUNK_LENGTH {
							world
                            .get_block(
                                neighborpos.get_x(),
                                neighborpos.get_y(),
                                neighborpos.get_z(),
                            )
						}else {
							chunk.get_block(tempblkpos.get_x(), tempblkpos.get_y(), tempblkpos.get_z())
						}.map_or(false, |blks| blks == BlockState::AIR);
                        if neighbor_block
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
        self.mark_dirty();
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
	/// 将提交上去的mesh
    mesh: HashMap<Vector2i,ChunkMesh>,
	// 暂存不提交的mesh，例如在视野外的mesh
	cached_mesh: HashMap<Vector2i,ChunkMesh>,
	// build mesh 等待队列
	chunk_mesh_to_build:Vec<Vector2i>,
    block_texture_plate: BlockTexturePlate,
	last_center_pos_when_building_mesh:Vector2f,
}
impl WorldMesh {
    pub fn new() -> Self {
        Self {
            mesh: HashMap::new(),
            block_texture_plate: BlockTexturePlate::new(),
            last_center_pos_when_building_mesh: Vector2f::new(0.0, 0.0),
            cached_mesh: HashMap::with_capacity(20),
            chunk_mesh_to_build: Vec::new(),
        }
    }
    pub fn add_chunk(&mut self, pos: Vector2i) {
        self.mesh.insert(pos.clone(),ChunkMesh {
            position: pos,
            vertices: Vec::new(),
            indices: Vec::new(),
            texture_list: Vec::new(),
            dirty: false,
        });
    }
	fn deal_with_buildlist(&mut self, world: &mut World, texture_manager: &TextureManager, block_registry: &BlockRegistry){
		let time_stamp=Instant::now();
		for _ in 0..5 {
			if self.chunk_mesh_to_build.len()==0 {
				return;
			}
			let chunkpos=self.chunk_mesh_to_build.remove(0);
			let chunk=self.mesh.get_mut(&chunkpos).unwrap();
			chunk.build_chunk_mesh(world, texture_manager, block_registry);
		}
		println!("build_mesh used time {} ms",Instant::now().duration_since(time_stamp).as_millis());
	}
	pub fn get_mesh(&mut self, world: &mut World, player: &Player, texture_manager: &TextureManager, block_registry: &BlockRegistry, render_settings:&RenderSettings) -> Vec<&mut ChunkMesh> {
		// 获取时更新
		let player_pos_2d=Vector2f::new(player.get_position().get_x(), player.get_position().get_z());
		if world.has_dirty_chunks(){
			self.build_mesh(world, player, texture_manager, block_registry, render_settings);
			
		}else if player_pos_2d.distance_to(&self.last_center_pos_when_building_mesh)>(render_settings.vision_distance*CHUNK_WIDTH) as f32/4.0 {
			self.build_mesh(world, player, texture_manager, block_registry, render_settings);
			let px=player_pos_2d.get_x();
			let py=player_pos_2d.get_y();
			// 变成所在区块的中心
			self.last_center_pos_when_building_mesh=Vector2f::new(px-px.rem_euclid(CHUNK_WIDTH as f32)+CHUNK_WIDTH as f32/2.0, py-py.rem_euclid(CHUNK_LENGTH as f32)+CHUNK_WIDTH as f32/2.0);
		}
		// 每次获取处理一部分mesh build
		self.deal_with_buildlist(world, texture_manager, block_registry);
		self.mesh.iter_mut().map(|(cpos,cmesh)| cmesh).collect()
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
			let out_of_vision_chunks:Vec<Vector2i>=self.mesh.iter().filter(|(chunkpos,chunkmesh)|{
				let chunk_center_pos:Vector2f={
					let chunkpos=*chunkpos;
					let mut c:Vector2f=chunkpos.clone().into();
					c.set_x(c.get_x()*CHUNK_WIDTH as f32);
					c.set_y(c.get_y()*CHUNK_LENGTH as f32);
					c+=Vector2f::new((CHUNK_WIDTH/2) as f32, (CHUNK_LENGTH/2) as f32);
					c
				};
				chunk_center_pos.distance_to(&playerpos) > (vision_distance*CHUNK_WIDTH) as f32
			}).map(|(chunkpos,chunkmesh)|{
				chunkpos.clone()
			}).collect();
			for chunkpos in out_of_vision_chunks {
				let mesh_to_cache=self.mesh.remove(&chunkpos).unwrap();
				// 缓存mesh
				self.cached_mesh.entry(chunkpos.clone()).or_insert(mesh_to_cache);

			}
			// 删去距离太远的缓存mesh
			self.cached_mesh.retain(|chunkpos,chunkmesh|{
				let chunk_center_pos:Vector2f={
					let mut c:Vector2f=chunkpos.clone().into();
					c.set_x(c.get_x()*CHUNK_WIDTH as f32);
					c.set_y(c.get_y()*CHUNK_LENGTH as f32);
					c+=Vector2f::new((CHUNK_WIDTH/2) as f32, (CHUNK_LENGTH/2) as f32);
					c
				};
				chunk_center_pos.distance_to(&playerpos) <= (vision_distance*CHUNK_WIDTH) as f32*1.5
			});
		}
		let dirty_chunks=world.get_dirty_chunks();
		let player_chunkpos=Vector2i::new(playerpos.get_x().div_euclid(CHUNK_WIDTH as f32) as i32, playerpos.get_y().div_euclid(CHUNK_LENGTH as f32) as i32);
		// 刷新dirty chunk 以及 添加新chunk
		for x in -vision_distance+player_chunkpos.get_x() as i32..=vision_distance+player_chunkpos.get_x() as i32 {
			for z in -vision_distance+player_chunkpos.get_y() as i32..=vision_distance+player_chunkpos.get_y() as i32 {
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
				self.mesh.entry(chunk_pos.clone()).and_modify(|m|{
					// 有
					if dirty_chunks.iter().find(|&v| v.clone()==chunk_pos).is_some() {
						// dirty, 需要构建	
						self.chunk_mesh_to_build.push(chunk_pos.clone());
						// m.build_chunk_mesh(world, texture_manager, block_registry)
					}
				}).or_insert_with(||{
					// 没有，需要创建mesh
					// 先看看缓存中有没有
					if let Some((cpos,mut cached_mesh)) = self.cached_mesh.remove_entry(&chunk_pos) {
					if dirty_chunks.iter().any(|v| *v==chunk_pos){
							// dirty, 需要构建	
							self.chunk_mesh_to_build.push(chunk_pos);
							// cached_mesh.build_chunk_mesh(world, texture_manager, block_registry)
						}
						cached_mesh
					}else {
						let mut newmesh = ChunkMesh::new(chunk_pos.clone());
						self.chunk_mesh_to_build.push(chunk_pos);
						// newmesh.build_chunk_mesh(world, texture_manager, block_registry);
						newmesh
					}
				});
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
