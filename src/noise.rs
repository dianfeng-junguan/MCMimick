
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

pub fn random_2d_default(x:f32, y:f32)->f32{
    let angular_speed_x=123.23423;
    let angular_speed_y=79.67868;
    let phase=0.0;
    let amplifiler_bef_mod=3543.234;
    random_noise(x + y*angular_speed_y/angular_speed_x, angular_speed_x, phase, amplifiler_bef_mod)
}
/// 多层噪声叠加的噪声
/// 
/// base_angular_speed 基波角速度
/// 
/// angular_speed_multiplier 角速度倍乘，下一个波角速度是上一个波的angular_speed_multiplier倍
/// 
/// base_amplitude 基波振幅
/// 
/// octaves 波数
/// 
/// decay 振幅衰减
/// 
/// scale_x, scale_y 伸缩
pub fn random_2d(x:f32, y:f32, base_angular_speed:(f32,f32), angular_speed_multiplier:f32, base_amplitude:f32, octaves:i32, decay:f32, scale:(f32,f32))->f32{
    let mut res=0.0;
    let mut total_ampl=0.0;
    for i in 0..octaves {
        let angular_speed_x=base_angular_speed.0*angular_speed_multiplier.powi(i);
        let angular_speed_y=base_angular_speed.1*angular_speed_multiplier.powi(i);
        let amplitude=base_amplitude*decay.powi(i);
        let phase=0.0;
        let amplifiler_bef_mod=3543.234;
        res+=random_noise(x *scale.0+ y*scale.1*angular_speed_y/angular_speed_x, angular_speed_x, phase, amplifiler_bef_mod)*amplitude;
        total_ampl+=amplitude;
    }
    res/total_ampl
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

    let base_angluar_speed=(123.23423,79.67868);
    let angular_speed_multiplier=2.0;
    let base_amplitude=35.432;
    let decay=0.5;
    let octaves=4;
    let scale=(1.0,1.0);
    let n00 = random_2d(x0, y0, base_angluar_speed, angular_speed_multiplier, base_amplitude, octaves, decay, scale);
    let n01 = random_2d(x0, y1, base_angluar_speed, angular_speed_multiplier, base_amplitude, octaves, decay, scale);
    let n10 = random_2d(x1, y0, base_angluar_speed, angular_speed_multiplier, base_amplitude, octaves, decay, scale);
    let n11 = random_2d(x1, y1, base_angluar_speed, angular_speed_multiplier, base_amplitude, octaves, decay, scale);

    let ix0 = lerp(n00, n10, sx);
    let ix1 = lerp(n01, n11, sx);
    (lerp(ix0, ix1, sy)+1.0)/2.0
}