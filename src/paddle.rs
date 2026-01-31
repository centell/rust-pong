use macroquad::prelude::*;

pub struct Paddle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Paddle {
    pub fn draw(&self) {
        draw_rectangle(self.x, self.y, self.width, self.height, WHITE);
    }

    pub fn move_up(&mut self, speed: f32) {
        self.y -= speed;
    }

    pub fn move_down(&mut self, speed: f32) {
        self.y += speed;
    }

    pub fn clamp_to_screen(&mut self) {
        if self.y < 0.0 {
            self.y = 0.0;
        }
        if self.y > screen_height() - self.height {
            self.y = screen_height() - self.height;
        }
    }

    pub fn center_y(&self) -> f32 {
        self.y + self.height / 2.0
    }
}
