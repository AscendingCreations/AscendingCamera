use glam::Mat4;
use glam::camera::rh;
#[derive(Clone, Copy, Debug)]
pub enum Projection {
    Orthographic {
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        near: f32,
        far: f32,
    },
    Perspective {
        fov: f32,
        aspect_ratio: f32,
        near: f32,
        far: f32,
    },
}

impl From<Projection> for Mat4 {
    fn from(proj: Projection) -> Mat4 {
        match proj {
            Projection::Orthographic {
                left,
                right,
                bottom,
                top,
                near,
                far,
            } => rh::proj::directx::orthographic(
                left, right, bottom, top, near, far,
            ),
            Projection::Perspective {
                fov,
                aspect_ratio,
                near,
                far,
            } => rh::proj::opengl::perspective(fov, aspect_ratio, near, far),
        }
    }
}
