use macroquad::prelude::*;

const PLAYER_SPEED: f32 = 325.0;
const PLAYER_HEIGHT: f32 = 150.0;

const WINDOW_WIDTH: f32 = 1000.0;
const WINDOW_HEIGHT: f32 = 500.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Advanced Pong".to_owned(),
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}

struct Ball {
    position: (f32, f32),
    velocity: (f32, f32),
    radius: f32,
}

impl Ball {
    pub fn new() -> Self {
        Self {
            position: (screen_width() / 2.0, screen_height() / 2.0),
            velocity: (-250.0, 0.0),
            radius: 8.0
        }
    }

    pub fn update(&mut self, dt: f32, paddle_rectangle: Rect) {
        self.position.0 += self.velocity.0 * dt;
        self.position.1 += self.velocity.1 * dt;

        if self.position.1 > paddle_rectangle.y && self.position.1 < paddle_rectangle.y + paddle_rectangle.h {
            if self.position.0 - self.radius < paddle_rectangle.x + paddle_rectangle.w || self.position.0 + self.radius < paddle_rectangle.x + paddle_rectangle.w {
                let offset = (paddle_rectangle.y + paddle_rectangle.h / 2.0) - self.position.1;
                
                let x_velocity = (1.0 / offset) * 500.0;
                let y_velocity = offset * 5.0;
                self.velocity = (-x_velocity, y_velocity)
            }
        }
    }

    pub fn draw(&self) {
        draw_circle(self.position.0, self.position.1, self.radius, WHITE);
    }
}

struct Paddle {
    rectangle: Rect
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
    let mut ball = Ball::new();
    let mut paddle1 = Paddle::new();

    loop {
        clear_background(BLACK);

        ball.update(get_frame_time(), paddle1.rectangle);
        paddle1.update(get_frame_time());
        ball.draw();
        paddle1.draw();

        next_frame().await
    }
}