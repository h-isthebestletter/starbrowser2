#[repr(C)]
#[derive(Debug, Clone)]
pub struct StarDrawData {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub bv: f32,
    pub absmag: f32,
}

#[repr(C)]
#[derive(Debug, Clone)]
pub struct LineDrawData {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
