#version 140
in vec4 vertex_color;
in vec2 tex_coord;
in vec3 out_normal;
out vec4 color;
uniform sampler2D text;
uniform vec3 light_direction;
void main(){
    
    color=texture(text, tex_coord)*max(0.3,-dot(out_normal,light_direction));
}