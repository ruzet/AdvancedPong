use macroquad::prelude::*;

struct Ball {
    position: (f32, f32),
    velocity: (f32, f32)
}

#[macroquad::main("Advanced Pong")]

async fn main() {
    let mut ball = Ball{position: (50.0, 50.0), velocity: (1.0, 0.0)};

    loop {
        clear_background(BLACK);

        draw_circle(ball.position.0, ball.position.1, 5.0, WHITE);
        ball.position.0 += ball.velocity.0;
        ball.position.1 += ball.velocity.1;

        next_frame().await
    }
}