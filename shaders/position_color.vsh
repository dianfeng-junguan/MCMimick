#version 140
in vec3 position;
in vec4 color;
out vec4 vertex_color;
void main(){
    gl_Position=vec4(position, 1.0);
    vertex_color=color;
}