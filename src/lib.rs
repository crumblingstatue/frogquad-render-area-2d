//! Provides a 2d render area with a camera.
//!
//! The render area has a "virtual" size that is independent of the actual window size.
//! Then it can be scaled to fit the actual window size.

#![warn(missing_docs)]

use frogquad::{
    Camera2D, Color, FrogCx,
    glam::{Vec2, vec2},
    texture::{DrawTextureParams, FilterMode, RenderTarget},
};

/// Acts as a regular screen with the specified dimensions when drawing to it,
/// but has functionality to be easily rescaled and centered.
pub struct RenderArea2D {
    render_target: RenderTarget,
    width: u16,
    height: u16,
    scale: u8,
    camera: Camera2D,
}

fn target(width: u16, height: u16) -> Vec2 {
    vec2(f32::from(width) / 2.0, f32::from(height) / 2.0)
}

impl RenderArea2D {
    /// Create a new render area with the specified virtual resolution.
    pub fn new(width: u16, height: u16, fc: &mut FrogCx) -> Self {
        let rt = fc.render_target(width.into(), height.into());
        let cam = Camera2D {
            render_target: Some(rt.clone()),
            zoom: vec2(2. / f32::from(width), 2. / f32::from(height)),
            target: target(width, height),
            ..Default::default()
        };
        let mut s = Self {
            width,
            height,
            render_target: rt,
            scale: 0,
            camera: cam,
        };
        s.render_target.texture.set_filter(fc, FilterMode::Nearest);
        s.set_scale_auto(fc);
        s
    }
    /// Sets this render area for drawing.
    ///
    /// Call this before drawing into the render area.
    pub fn set(&self, fc: &mut FrogCx) {
        fc.set_camera(&self.camera);
    }
    /// Set the scale to an integer amount. 2 is 2x zoom for example.
    pub fn set_scale(&mut self, amount: u8) {
        self.scale = amount;
    }
    /// Set the scale automatically to fit the window size.
    pub fn set_scale_auto(&mut self, fc: &FrogCx) {
        self.scale = self.auto_scale(fc);
    }
    /// Get the biggest scale that still fits on the screen
    pub fn auto_scale(&self, fc: &FrogCx) -> u8 {
        let hor_ratio = fc.screen_width() / f32::from(self.width);
        let ver_ratio = fc.screen_height() / f32::from(self.height);
        (if hor_ratio < ver_ratio {
            hor_ratio
        } else {
            ver_ratio
        }) as u8
    }
    /// Get the integer scale
    pub fn scale(&self) -> u8 {
        self.scale
    }
    /// Draw this render area to the window.
    ///
    /// You need to first set the default camera with macroquad's `set_default_camera()`.
    pub fn draw(&self, fc: &mut FrogCx) {
        let params = DrawTextureParams {
            dest_size: Some(vec2(
                f32::from(self.width) * f32::from(self.scale),
                f32::from(self.height) * f32::from(self.scale),
            )),
            ..Default::default()
        };
        let (x_off, y_off) = self.screen_offset(fc);
        fc.draw_texture_ex(
            &self.render_target.texture,
            x_off,
            y_off,
            Color::WHITE,
            params,
        );
    }
    /// Gives mouse position translated to the render area coordinates
    pub fn mouse_position(&self, fc: &FrogCx) -> (f32, f32) {
        let (mx, my) = fc.mouse_position();
        let (x_off, y_off) = self.screen_offset(fc);
        (
            ((mx - x_off) / f32::from(self.scale)).floor(),
            ((my - y_off) / f32::from(self.scale)).floor(),
        )
    }
    /// Gives mouse position translated to the render area coordinates, including camera offset
    pub fn mouse_position_cam(&self, fc: &FrogCx) -> (f32, f32) {
        let (mx, my) = self.mouse_position(fc);
        let offs = self.camera.target - target(self.width, self.height);
        (mx + offs.x, my + offs.y)
    }
    /// Returns the offset of this render area on the screen
    pub fn screen_offset(&self, fc: &FrogCx) -> (f32, f32) {
        (
            (fc.screen_width() - f32::from(self.width) * f32::from(self.scale)) / 2.0,
            (fc.screen_height() - f32::from(self.height) * f32::from(self.scale)) / 2.0,
        )
    }
    /// Move the camera (x, y) by the specified amounts
    pub fn move_camera(&mut self, x: f32, y: f32) {
        self.camera.target += vec2(x, y);
    }
    /// Center the camera on (x, y)
    pub fn center_camera(&mut self, x: f32, y: f32) {
        self.camera.target = vec2(x, y);
    }
}
