# 26-05-22

1. 完成重构

App
	window
	app\_time
	World 世界
		time 世界运行时间
		Chunk 区块
			Blocks 方块
	TextureManager  管理材质
		textures
	GameRenderer  负责控制渲染
		display
		programs  着色器程序
		WorldRenderer  世界渲染
			WorldMesh
				Chunkmesh
					verts
					indices
					
app.onRedrawRequest()
	GameRenderer.render(texturemanager)
		Worldrenderer.render(texturemanager,world)
			n个不同部分:方块，天空盒 etc.
			terrain_mesh=Worldmesh.build\_mesh(world)
				Chunkmesh.build\_mesh(world,chunkpos)
			uploadMesh(terrain\_mesh)
			selectProgram(terrain\_shader)
			uniform(texture:texturemanager.get\_texture())
			draw()
			

# 26-05-31

1. ✔ 完成无限世界生成
	-  要优化mesh生成
2. 添加其他方块
3. 添加碰撞箱
4. 文字渲染
