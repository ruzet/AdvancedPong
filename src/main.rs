use macroquad::prelude::*;

const PLAYER_SPEED: f32 = 325.0;
const PLAYER_HEIGHT: f32 = 150.0;

const WINDOW_WIDTH: f32 = 1000.0;
const WINDOW_HEIGHT: f32 = 500.0;

struct Ball {
    position: (f32, f32),
    velocity: (f32, f32)
}

struct Paddle {
    rectangle: Rect
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Advanced Pong".to_owned(),
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}

impl Paddle {
    pub fn new() -> Self {
        Self {
            rectangle: Rect::new(100.0, 100.0, 20.0, PLAYER_HEIGHT)
        }
    }

    pub fn update(&mut self, dt: f32) {
        let mut y_move = 0f32;
        if is_key_down(KeyCode::Up) {
            y_move -= 1f32;
        } else if is_key_down(KeyCode::Down) {
            y_move += 1f32;
        }

        self.rectangle.y += y_move * dt * PLAYER_SPEED;

        if self.rectangle.y > WINDOW_HEIGHT - PLAYER_HEIGHT {
            self.rectangle.y = WINDOW_HEIGHT - PLAYER_HEIGHT
        }
        if self.rectangle.y < 0.0 {
            self.rectangle.y = 0.0
        }
    }

    pub fn draw(&self) {
        draw_rectangle(self.rectangle.x, self.rectangle.y, self.rectangle.w, self.rectangle.h, WHITE);
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut ball = Ball{position: (screen_width() / 2.0, screen_height() / 2.0), velocity: (0.0, 0.0)};
    let mut paddle1 = Paddle::new();

    loop {
        clear_background(BLACK);

        draw_circle(ball.position.0, ball.position.1, 10.0, WHITE);
        ball.position.0 += ball.velocity.0;
        ball.position.1 += ball.velocity.1;
        paddle1.update(get_frame_time());
        paddle1.draw();

        next_frame().await
    }
}