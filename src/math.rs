use rbx_dom_weak::types::{CFrame, Matrix3, Vector3};

pub fn cframe(position: [f32; 3], rows: [[f32; 3]; 3]) -> CFrame {
    let v = |[x, y, z]: [f32; 3]| Vector3::new(x, y, z);
    CFrame::new(
        v(position),
        Matrix3::new(v(rows[0]), v(rows[1]), v(rows[2])),
    )
}

pub fn to_glam(cf: CFrame) -> (glam::Vec3, glam::Mat3) {
    let v = |v: Vector3| glam::Vec3::new(v.x, v.y, v.z);
    let o = cf.orientation;
    (
        v(cf.position),
        glam::Mat3::from_cols(v(o.x), v(o.y), v(o.z)).transpose(),
    )
}

pub fn orientation_degrees(cf: CFrame) -> [f32; 3] {
    let (_, rotation) = to_glam(cf);
    let (y, x, z) = rotation.to_euler(glam::EulerRot::YXZ);
    [x, y, z].map(f32::to_degrees)
}

pub fn with_orientation_degrees(cf: CFrame, degrees: [f32; 3]) -> CFrame {
    let [x, y, z] = degrees.map(f32::to_radians);
    let rotation = glam::Mat3::from_euler(glam::EulerRot::YXZ, y, x, z);
    let row = |i| rotation.row(i).to_array();
    let p = cf.position;
    cframe([p.x, p.y, p.z], [row(0), row(1), row(2)])
}
