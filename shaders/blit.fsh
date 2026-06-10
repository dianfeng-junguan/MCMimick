#version 140
in vec4 vertex_color;
in vec2 tex_coord;
out vec4 color;
uniform sampler2D text;

void main(){
    vec4 sampled = texture(text, tex_coord);
    color = vec4(vertex_color.rgb, vertex_color.a * sampled.a);
}
