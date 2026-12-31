#version 140
in vec4 vertex_color;
in vec2 tex_coord;
in vec3 out_normal;
flat in int text_ind;
out vec4 color;
uniform sampler2DArray text;
uniform vec3 light_direction;

void main(){
    
    color=texture(text, vec3(tex_coord,text_ind))*max(0.3,-dot(out_normal,light_direction));
}