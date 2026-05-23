#version 140
in vec3 position;
in vec4 color;
in vec2 uv;
in vec3 normal;
uniform mat4 transform;
uniform mat4 perspective;
uniform mat4 view;
out vec4 vertex_color;
out vec2 tex_coord;
out vec3 out_normal;
void main(){
    gl_Position=perspective*view*transform*vec4(position, 1.0);
    vertex_color=color;
    tex_coord=uv;
    out_normal=normal;
}