#version 140
in vec3 position;
in vec4 color;
in vec2 uv;
in vec3 normal;
in int texture_index;
out vec4 vertex_color;
out vec2 tex_coord;
void main(){
    gl_Position=vec4(position, 1.0);
    vertex_color=color;
    tex_coord=uv;
}