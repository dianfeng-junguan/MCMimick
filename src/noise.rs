
/// 生成一个-1到1之间的随机噪声值
pub fn random_noise(v:f32,angular_speed:f32,phase:f32,amplifiler_bef_mod:f32)->f32{
    (v*angular_speed + phase).sin() * amplifiler_bef_mod % 1.0
}
pub fn random_noise_default(v:f32)->f32{
    random_noise(v, 123.23423, 0.0, 3543.234)
}
pub fn random_range(min:f32, max:f32, v:f32)->f32{
    min + (max - min) * random_noise_default(v)
}

pub fn random_2d(x:f32, y:f32)->f32{
    let angular_speed_x=123.23423;
    let angular_speed_y=79.67868;
    let phase=0.0;
    let amplifiler_bef_mod=3543.234;
    random_noise(x*angular_speed_x + y*angular_speed_y/angular_speed_x, angular_speed_x, phase, amplifiler_bef_mod)
}
fn smoothstep(t:f32)->f32{
    t * t * (3.0 - 2.0 * t)
}
fn lerp(a:f32, b:f32, t:f32)->f32{
    a + t * (b - a)
}

/// 二维柏林噪声。网格以1为边长，在中间插值。输出值在0到1之间
pub fn perlin_noise_2d(x:f32, y:f32)->f32{
    let x0 = x.floor();
    let y0 = y.floor();
    let x1 = x0 + 1.0;
    let y1 = y0 + 1.0;

    let sx = smoothstep(x - x0);
    let sy = smoothstep(y - y0);

    let n00 = random_2d(x0, y0);
    let n01 = random_2d(x0, y1);
    let n10 = random_2d(x1, y0);
    let n11 = random_2d(x1, y1);

    let ix0 = lerp(n00, n10, sx);
    let ix1 = lerp(n01, n11, sx);
    (lerp(ix0, ix1, sy)+1.0)/2.0
}