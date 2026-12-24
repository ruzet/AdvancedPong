use macroquad::prelude::*;

struct Ball {
    position: (f32, f32),
    velocity: (f32, f32)
}

struct Paddle {
    rectangle: Rect
}

impl Paddle {
    pub fn new() -> Self {
        Self {
            rectangle: Rect::new(100.0, 100.0, 20.0, 150.0)
        }
    }

    pub fn draw(&self) {
        draw_rectangle(self.rectangle.x, self.rectangle.y, self.rectangle.w, self.rectangle.h, WHITE);
    }
}

#[macroquad::main("Advanced Pong")]
async fn main() {
    request_new_screen_size(1000.0, 500.0);
    let mut ball = Ball{position: (screen_width() / 2.0, screen_height() / 2.0), velocity: (0.0, 0.0)};
    let mut paddle1 = Paddle::new();

    loop {
        clear_background(BLACK);

        draw_circle(ball.position.0, ball.position.1, 10.0, WHITE);
        ball.position.0 += ball.velocity.0;
        ball.position.1 += ball.velocity.1;
        paddle1.draw();

        next_frame().await
    }
}