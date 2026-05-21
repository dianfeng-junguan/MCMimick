#version 140
in vec4 vertex_color;
in vec2 tex_coord;
out vec4 color;
uniform sampler2D text;
void main(){
    color=texture(text, tex_coord);
}