/// Zoom / fit / rotation state for the canvas image.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum FitMode {
    FitWindow,
    FitWidth,
    FitHeight,
    ActualSize,
    Free,
}

#[derive(Debug, Clone, Copy)]
pub struct ZoomState {
    pub scale: f32,
    pub offset: egui::Vec2,
    pub fit_mode: FitMode,
    /// Quarter turns clockwise: 0..=3
    pub rotation: u8,
}

impl Default for ZoomState {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset: egui::Vec2::ZERO,
            fit_mode: FitMode::FitWindow,
            rotation: 0,
        }
    }
}

impl ZoomState {
    pub fn reset(&mut self) {
        self.scale = 1.0;
        self.offset = egui::Vec2::ZERO;
        self.fit_mode = FitMode::FitWindow;
    }

    pub fn reset_keep_lock(&mut self) {
        // Lock keeps scale/offset/rotation: do nothing.
    }

    pub fn zoom_in(&mut self) {
        self.fit_mode = FitMode::Free;
        self.scale = (self.scale * 1.25).clamp(0.1, 16.0);
    }

    pub fn zoom_out(&mut self) {
        self.fit_mode = FitMode::Free;
        self.scale = (self.scale / 1.25).clamp(0.1, 16.0);
    }

    pub fn zoom_at(&mut self, factor: f32) {
        self.fit_mode = FitMode::Free;
        self.scale = (self.scale * factor).clamp(0.1, 16.0);
    }

    pub fn fit_window(&mut self) {
        self.fit_mode = FitMode::FitWindow;
        self.offset = egui::Vec2::ZERO;
    }

    pub fn fit_width(&mut self) {
        self.fit_mode = FitMode::FitWidth;
        self.offset = egui::Vec2::ZERO;
    }

    pub fn fit_height(&mut self) {
        self.fit_mode = FitMode::FitHeight;
        self.offset = egui::Vec2::ZERO;
    }

    pub fn actual_size(&mut self) {
        self.fit_mode = FitMode::ActualSize;
        self.scale = 1.0;
        self.offset = egui::Vec2::ZERO;
    }

    pub fn rotate_cw(&mut self) {
        self.rotation = (self.rotation + 1) % 4;
    }

    pub fn rotate_ccw(&mut self) {
        self.rotation = (self.rotation + 3) % 4;
    }

    pub fn swapped_dimensions(&self) -> bool {
        self.rotation % 2 == 1
    }

    /// Compute the draw size for an image of `img` inside `available`,
    /// honoring fit mode / free zoom. Returns (draw_width, draw_height)
    /// in screen points, accounting for rotation swap. Image dimensions are
    /// physical pixels: at 100%, one image pixel occupies one screen pixel.
    pub fn draw_size(
        &self,
        img_w: f32,
        img_h: f32,
        avail_w: f32,
        avail_h: f32,
        pixels_per_point: f32,
    ) -> (f32, f32) {
        if img_w <= 0.0 || img_h <= 0.0 || avail_w <= 0.0 || avail_h <= 0.0 {
            return (0.0, 0.0);
        }
        let (ew, eh) = if self.swapped_dimensions() {
            (img_h, img_w)
        } else {
            (img_w, img_h)
        };
        match self.fit_mode {
            FitMode::FitWindow => {
                let s = (avail_w / ew).min(avail_h / eh);
                (ew * s, eh * s)
            }
            FitMode::FitWidth => {
                let s = avail_w / ew;
                (ew * s, eh * s)
            }
            FitMode::FitHeight => {
                let s = avail_h / eh;
                (ew * s, eh * s)
            }
            FitMode::ActualSize => (ew / pixels_per_point, eh / pixels_per_point),
            FitMode::Free => (
                ew * self.scale / pixels_per_point,
                eh * self.scale / pixels_per_point,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_window_scales_to_fit() {
        let z = ZoomState::default();
        // 200x100 image in 100x100 box -> 100x50
        let (w, h) = z.draw_size(200.0, 100.0, 100.0, 100.0, 1.0);
        assert!((w - 100.0).abs() < 0.01);
        assert!((h - 50.0).abs() < 0.01);
    }

    #[test]
    fn zoom_clamps() {
        let mut z = ZoomState::default();
        for _ in 0..40 {
            z.zoom_in();
        }
        assert!(z.scale <= 16.0);
        for _ in 0..80 {
            z.zoom_out();
        }
        assert!(z.scale >= 0.1);
    }

    #[test]
    fn rotation_swaps_dimensions() {
        let mut z = ZoomState::default();
        assert!(!z.swapped_dimensions());
        z.rotate_cw();
        assert!(z.swapped_dimensions());
        z.rotate_cw();
        assert!(!z.swapped_dimensions());
        z.rotate_ccw();
        assert!(z.swapped_dimensions());
    }

    #[test]
    fn actual_size_ignores_scale() {
        let mut z = ZoomState::default();
        z.actual_size();
        let (w, h) = z.draw_size(300.0, 200.0, 800.0, 600.0, 1.0);
        assert_eq!((w as i32, h as i32), (300, 200));
    }

    #[test]
    fn original_size_matches_physical_pixels_on_high_dpi_displays() {
        let mut z = ZoomState::default();
        z.actual_size();
        for dpi in [1.0, 1.5, 2.0, 3.0] {
            let (w, h) = z.draw_size(800.0, 600.0, 1000.0, 800.0, dpi);
            assert!((w * dpi - 800.0).abs() < 0.01);
            assert!((h * dpi - 600.0).abs() < 0.01);
        }
        z.rotate_cw();
        assert_eq!(z.draw_size(800.0, 600.0, 1000.0, 800.0, 2.0), (300.0, 400.0));
    }

    #[test]
    fn zoom_from_original_size_is_relative_to_physical_pixels() {
        let mut z = ZoomState::default();
        z.actual_size();
        z.zoom_in();
        assert_eq!(z.draw_size(800.0, 600.0, 1000.0, 800.0, 2.0), (500.0, 375.0));
    }

    #[test]
    fn fit_modes_are_independent_of_display_density() {
        let mut z = ZoomState::default();
        for mode in [FitMode::FitWindow, FitMode::FitWidth, FitMode::FitHeight] {
            z.fit_mode = mode;
            assert_eq!(
                z.draw_size(800.0, 600.0, 1000.0, 800.0, 1.0),
                z.draw_size(800.0, 600.0, 1000.0, 800.0, 2.0),
            );
        }
    }
}
