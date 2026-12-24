use macroquad::prelude::*;

struct Ball {
    position: (f32, f32),
    velocity: (f32, f32)
}

#[macroquad::main("Advanced Pong")]

async fn main() {
    request_new_screen_size(1000.0, 500.0);
    let mut ball = Ball{position: (screen_width() / 2.0, screen_height() / 2.0), velocity: (0.0, 0.0)};

    loop {
        clear_background(BLACK);

        draw_circle(ball.position.0, ball.position.1, 10.0, WHITE);
        ball.position.0 += ball.velocity.0;
        ball.position.1 += ball.velocity.1;

        next_frame().await
    }
}