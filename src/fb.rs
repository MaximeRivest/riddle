//! Geometry helpers. Drawing lives in surface.rs.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Reference geometry the layout was designed for (reMarkable Paper Pro).
pub const REF_W: usize = 1620;
pub const REF_H: usize = 2160;

// Actual panel geometry, set once by the display backend at startup.
// Defaults to the Paper Pro so anything that runs before the display is
// opened (tests, --oracle-test) keeps the old behaviour.
static SCREEN_W_RT: AtomicUsize = AtomicUsize::new(REF_W);
static SCREEN_H_RT: AtomicUsize = AtomicUsize::new(REF_H);

/// Record the real panel size (e.g. 960x1696 on the Paper Pro Move).
pub fn set_screen_size(w: usize, h: usize) {
    if w > 0 && h > 0 {
        SCREEN_W_RT.store(w, Ordering::Relaxed);
        SCREEN_H_RT.store(h, Ordering::Relaxed);
    }
}

#[inline]
pub fn screen_w() -> usize {
    SCREEN_W_RT.load(Ordering::Relaxed)
}

#[inline]
pub fn screen_h() -> usize {
    SCREEN_H_RT.load(Ordering::Relaxed)
}

/// Width relative to the Paper Pro, for scaling layout constants
/// (1.0 on the Paper Pro, ~0.59 on the Paper Pro Move).
pub fn ui_scale() -> f32 {
    screen_w() as f32 / REF_W as f32
}

/// Grow-only pixel bounding box, used to build update/dissolve regions.
#[derive(Clone, Copy, Debug)]
pub struct BBox {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl BBox {
    pub fn empty() -> Self {
        Self {
            x0: i32::MAX,
            y0: i32::MAX,
            x1: i32::MIN,
            y1: i32::MIN,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.x0 > self.x1
    }
    pub fn add(&mut self, x: i32, y: i32, margin: i32) {
        self.x0 = self.x0.min(x - margin).max(0);
        self.y0 = self.y0.min(y - margin).max(0);
        self.x1 = self.x1.max(x + margin).min(screen_w() as i32 - 1);
        self.y1 = self.y1.max(y + margin).min(screen_h() as i32 - 1);
    }
    pub fn rect(&self) -> (i32, i32, i32, i32) {
        (
            self.x0,
            self.y0,
            self.x1 - self.x0 + 1,
            self.y1 - self.y0 + 1,
        )
    }
}
