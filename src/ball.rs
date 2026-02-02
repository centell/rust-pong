use macroquad::prelude::*;

pub struct Ball {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub vx: f32, // x 방향 속도 (velocity x)
    pub vy: f32, // y 방향 속도 (velocity y)
}

impl Ball {
    pub fn draw(&self) {
        draw_circle(self.x, self.y, self.radius, YELLOW);
    }

    pub fn update(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
    }

    pub fn bounce_x(&mut self) {
        self.vx = -self.vx;
    }

    pub fn bounce_y(&mut self) {
        self.vy = -self.vy;
    }

    pub fn reset(&mut self) {
        self.x = screen_width() / 2.0;
        self.y = screen_height() / 2.0;
        self.vx = if rand::gen_range(0, 2) == 0 {
            4.0
        } else {
            -4.0
        };
        self.vy = rand::gen_range(-3.0f32, 3.0f32)
    }

    pub fn y_wall_bounce(&mut self) {
        if self.y - self.radius < 0.0 {
            self.y = self.radius;
            self.bounce_y();
        }
        if self.y + self.radius > screen_height() {
            self.y = screen_height() - self.radius;
            self.bounce_y();
        }
    }
}
