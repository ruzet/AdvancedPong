use macroquad::prelude::*;

struct Ball {
    position: (i32, i32),
    velocity: (i32, i32)
}

#[macroquad::main("Advanced Pong")]

async fn main() {
    let mut ball = Ball{position: (50, 50), velocity: (50, 50)};

    loop {
        clear_background(BLACK);

        next_frame().await
    }
}