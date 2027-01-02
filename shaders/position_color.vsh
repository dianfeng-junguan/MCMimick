#version 140
in vec3 position;
in vec4 color;
uniform mat4 transform;
uniform mat4 perspective;
uniform mat4 view;
out vec4 vertex_color;
void main(){
    gl_Position=perspective*view*transform*vec4(position, 1.0);
    vertex_color=color;
}