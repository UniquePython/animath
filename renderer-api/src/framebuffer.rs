use std::ops::{Index, IndexMut};

use engine_core::Color;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameBuffer {
    width: usize,
    height: usize,
    buffer: Vec<Color>,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(
            width > 0 && height > 0,
            "FrameBuffer dimensions must be positive"
        );

        let count = width
            .checked_mul(height)
            .expect("FrameBuffer dimensions too big");

        Self {
            width,
            height,
            buffer: vec![Color::TRANSPARENT; count],
        }
    }

    pub fn fill(&mut self, color: impl Into<Color>) {
        self.buffer.fill(color.into());
    }

    pub fn clear(&mut self) {
        self.fill(Color::TRANSPARENT);
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub fn to_rgba_bytes(&self) -> Vec<u8> {
        let capacity = (self.width * self.height)
            .checked_mul(4)
            .expect("Framebuffer dimensions too big");

        let mut bytes: Vec<u8> = Vec::with_capacity(capacity);

        for y in 0..self.height {
            for x in 0..self.width {
                let color = self[(x, y)];
                bytes.push(color.r());
                bytes.push(color.g());
                bytes.push(color.b());
                bytes.push(color.a());
            }
        }

        bytes
    }
}

impl Index<(usize, usize)> for FrameBuffer {
    type Output = Color;

    fn index(&self, (x, y): (usize, usize)) -> &Color {
        assert!(
            x < self.width && y < self.height,
            "pixel index out of bounds"
        );
        &self.buffer[y * self.width + x]
    }
}

impl IndexMut<(usize, usize)> for FrameBuffer {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Color {
        assert!(
            x < self.width && y < self.height,
            "pixel index out of bounds"
        );
        &mut self.buffer[y * self.width + x]
    }
}
