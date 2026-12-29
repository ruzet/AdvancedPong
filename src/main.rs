use macroquad::{audio::{self, Sound}, prelude::*};

const PLAYER_SPEED: f32 = 325.0;
const PLAYER_HEIGHT: f32 = 150.0;

const WINDOW_WIDTH: f32 = 1000.0;
const WINDOW_HEIGHT: f32 = 500.0;

const STARTING_BALL_SPEED: f32 = 200.0;
const BALL_SPEED_INCREMENT: f32 = 1.1;

const PERFECT_CHARGE_PIXEL_LENIENCY: f32 = 10.0;
const GOOD_CHARGE_PIXEL_LENIENCY: f32 = 15.0;
const MID_CHARGE_PIXEL_LENIENCY: f32 = -25.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Advanced Pong".to_owned(),
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    }
}

struct Ball {
    position: (f32, f32),
    velocity: (f32, f32),
    current_speed: f32,
    radius: f32,
    serve_delay: f32
}

impl Ball {
    pub fn new() -> Self {
        Self {
            position: (screen_width() / 2.0, screen_height() / 2.0),
            velocity: (-STARTING_BALL_SPEED, 0.0),
            radius: 8.0,
            current_speed: STARTING_BALL_SPEED,
            serve_delay: 3.0
        }
    }

    pub fn bounce(&mut self, paddle: &Paddle, speed_increment: f32, permanent: bool) {
        let speed = if permanent {
            self.current_speed *= speed_increment;
            self.current_speed
        } else {
            self.current_speed * speed_increment
        };

        let offset = (((paddle.rectangle.y + (paddle.rectangle.h / 2.0)) - self.position.1) / (paddle.rectangle.h / 2.0)).clamp(-1.0, 1.0);
        let x_velocity = offset.cos() * speed * paddle.direction;
        let y_velocity = -offset.sin() * speed;
        self.velocity = (x_velocity, y_velocity)
    }

    pub fn collision(&mut self, paddle: &Paddle) {
        let mut bounce = false;
        let front = paddle.get_front();

        if paddle.charge > 0.0 {return}
        if self.position.1 > paddle.rectangle.y && self.position.1 < paddle.rectangle.y + paddle.rectangle.h {
            if self.position.0 - self.radius < paddle.rectangle.x + paddle.rectangle.w || self.position.0 + self.radius < paddle.rectangle.x + paddle.rectangle.w {
                if self.velocity.0.signum() != paddle.direction {
                    if paddle.direction == 1.0 {
                        if self.position.0 - self.radius < front && self.position.0 + self.radius > paddle.rectangle.x {
                            bounce = true;
                            self.position.0 = front + self.radius;
                        }
                    } else {
                        if self.position.0 + self.radius > front && self.position.0 - self.radius < paddle.rectangle.x + paddle.rectangle.w {
                            bounce = true;
                            self.position.0 = front - self.radius;
                        }
                    }
                }
            }

            if bounce == true {self.bounce(paddle, BALL_SPEED_INCREMENT, true);}
        }
    }

    pub fn score_detection(&mut self) -> f32 {
        if self.position.0 - self.radius < 0.0 {
            return -1.0
        } else if self.position.0 + self.radius > screen_width() {
            return 1.0
        }

        0.0
    }

    pub fn update(&mut self, dt: f32) {
        if self.serve_delay > 0.0 {self.serve_delay -= dt; return}
        if self.position.1 - self.radius < 0.0 {
            self.position.1 = self.radius;
            self.velocity.1 *= -1.0;
        } else if self.position.1 + self.radius > screen_height() {
            self.position.1 = screen_height() - self.radius;
            self.velocity.1 *= -1.0;
        }

        self.position.0 += self.velocity.0 * dt;
        self.position.1 += self.velocity.1 * dt;
    }

    pub fn draw(&self) {
        draw_circle(self.position.0, self.position.1, self.radius, BLUE);
    }
}

struct Paddle {
    bot: bool,
    rectangle: Rect,
    charge: f32,
    max_charge: f32,
    direction: f32
}

impl Paddle {
    pub fn new() -> Self {
        Self {
            bot: false,
            rectangle: Rect::new(100.0, 100.0, 20.0, PLAYER_HEIGHT),
            charge: 0.0,
            max_charge: 100.0,
            direction: 1.0
        }
    }

    pub fn get_front(&self) -> f32 {if self.direction == 1.0 {self.rectangle.x + self.rectangle.w} else {self.rectangle.x}}
    fn get_multiplier(&self, multiplier: f32) -> f32 {
        let charge_ratio = self.charge / self.max_charge;
        let charge_multiplier = 1.0 + multiplier * charge_ratio;
        charge_multiplier
    }

    pub fn update(&mut self, dt: f32, ball: &mut Ball, hitstop: &mut f32, parry_sound: &Sound) {
        let mut y_move = 0f32;
        
        if self.bot == false {
            if is_key_down(KeyCode::Up) {
                y_move -= 1f32;
            } else if is_key_down(KeyCode::Down) {
                y_move += 1f32;
            }

            if is_key_down(KeyCode::Space) {
                self.charge += 2.0;
                if self.charge > self.max_charge {self.charge = self.max_charge}
            } else if is_key_released(KeyCode::Space) {
                let offset = (ball.position.0 - self.get_front()) * self.direction;
                let ball_speed = (ball.velocity.0 * ball.velocity.0 + ball.velocity.1 * ball.velocity.1).sqrt();
                let permanent = ball_speed < 500.0;

                if ball.position.0 <= GOOD_CHARGE_PIXEL_LENIENCY && ball.position.0 >= 40.0 {
                    if ball.position.0 < self.rectangle.y || ball.position.0 > self.rectangle.y + self.rectangle.h {
                        if offset.abs() < PERFECT_CHARGE_PIXEL_LENIENCY {
                            ball.bounce(&self, if permanent {self.get_multiplier(0.4)} else {self.get_multiplier(0.7)}, permanent);
                            if ball_speed > 300.0 {*hitstop = 0.85; audio::play_sound_once(&parry_sound);};
                        } else if offset.abs() < GOOD_CHARGE_PIXEL_LENIENCY {
                            ball.bounce(&self, self.get_multiplier(0.3), permanent);
                            if ball_speed > 300.0 {*hitstop = 0.5; audio::play_sound_once(&parry_sound);};
                        } else if offset < MID_CHARGE_PIXEL_LENIENCY {
                            ball.bounce(&self, self.get_multiplier(-0.05), false);
                        } else {
                            ball.bounce(&self, self.get_multiplier(-0.3), false);
                        }
                    }
                }

                self.charge = 0.0;
            }
        } else {
            y_move += 1f32 * (ball.position.1 - self.rectangle.y).signum();
        }

        self.rectangle.y += y_move * dt * if self.charge > 0.0 {PLAYER_SPEED / 3.0} else {PLAYER_SPEED};
        if self.rectangle.y > WINDOW_HEIGHT - PLAYER_HEIGHT {self.rectangle.y = WINDOW_HEIGHT - PLAYER_HEIGHT}
        if self.rectangle.y < 0.0 {self.rectangle.y = 0.0}
    }

    pub fn draw(&self) {
        draw_rectangle(self.rectangle.x - (self.charge / 2.0), self.rectangle.y, self.rectangle.w, self.rectangle.h, WHITE);
        if self.charge > 0.0 {draw_rectangle(self.rectangle.x, self.rectangle.y, self.rectangle.w, self.rectangle.h, Color::new(1.00, 1.00, 1.00, 0.10))}
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut balls: Vec<Ball> = vec![Ball::new()];
    let mut player_score = 0.0;
    let mut bot_score = 0.0;
    let mut player_paddle = Paddle::new();
    let mut bot_paddle = Paddle::new();
    let mut hitstop = 0.0;
    let mut game_state = "Menu";
    let mut menu_option = 1;
    let mut pause_option = 2;
    let parry_sound = audio::load_sound_from_bytes(include_bytes!("../assets/parry-ultrakill.wav")) .await.unwrap();
    bot_paddle.bot = true;
    bot_paddle.direction = -1.0;
    bot_paddle.rectangle.x = 900.0;

    fn draw_centered_text(text: &str, center_x: f32, y: f32, font_size: f32, color: Color) {
        let dims = measure_text(text, None, font_size as u16, 1.0);
        draw_text(text, center_x - dims.width * 0.5, y, font_size, color);
    }

    fn draw_centered_option(text: &str, center_x: f32, y: f32, font_size: f32, selected: bool) {
        let dims = measure_text(text, None, font_size as u16, 1.0);
        let pad_x = 16.0;
        let pad_y = 8.0;

        if selected {
            draw_rectangle(center_x - dims.width * 0.5 - pad_x, y - dims.height - pad_y, dims.width + pad_x * 2.0, dims.height + pad_y * 2.0, WHITE);
            draw_centered_text(text, center_x, y, font_size, BLACK);
        } else {
            draw_centered_text(text, center_x, y, font_size, WHITE);
        }
    }

    loop {
        clear_background(BLACK);

        if game_state == "Menu" {
            draw_centered_text("Advanced Pong", screen_width() / 2.0, 100.0, 100.0, WHITE);
            draw_centered_text("Pong with more mechanics! - First to 7", screen_width() / 2.0, 150.0, 35.0, WHITE);

            if is_key_pressed(KeyCode::Down) {
                if menu_option > 0 {menu_option -= 1}
            } else if is_key_pressed(KeyCode::Up) {
                if menu_option < 1 {menu_option += 1}
            }

            draw_centered_option("Play", screen_width() / 2.0, 350.0, 70.0, menu_option == 1);
            draw_centered_option("Quit", screen_width() / 2.0, 425.0, 70.0, menu_option == 0);

            if is_key_pressed(KeyCode::Enter) {
                if menu_option == 1 {
                    game_state = "Playing"
                } else if menu_option == 0 {
                    std::process::exit(0)
                }
            }
        } else if game_state == "EndScreen" {
            let win_text = if player_score >= 7.0 {"Player 1".to_string()} else {"Player 2".to_string()} + " won!";
            draw_centered_text(&win_text, screen_width() / 2.0, 100.0, 100.0, WHITE);
            draw_centered_text(&("Player 1 score: ".to_string() + &player_score.to_string()), screen_width() / 2.0, 150.0, 50.0, WHITE);
            draw_centered_text(&("Player 2 score: ".to_string() + &bot_score.to_string()), screen_width() / 2.0, 200.0, 50.0, WHITE);
            draw_centered_option("Menu", screen_width() / 2.0, 400.0, 80.0, true);

            if is_key_pressed(KeyCode::Enter) {game_state = "Menu"; menu_option = 1;}
        } else if game_state == "Paused" {
            draw_centered_text("Paused", screen_width() / 2.0, 100.0, 100.0, WHITE);
            draw_centered_option("Resume", screen_width() / 2.0, 250.0, 70.0, pause_option == 2);
            draw_centered_option("Menu", screen_width() / 2.0, 325.0, 70.0, pause_option == 1);
            draw_centered_option("Quit", screen_width() / 2.0, 400.0, 70.0, pause_option == 0);

            if is_key_pressed(KeyCode::Down) {
                if pause_option > 0 {pause_option -= 1}
            } else if is_key_pressed(KeyCode::Up) {
                if pause_option < 2 {pause_option += 1}
            }

            if is_key_pressed(KeyCode::Enter) {
                if pause_option == 2 {
                    game_state = "Playing"
                } else if pause_option == 1 {
                    game_state = "Menu";
                    menu_option = 1;
                } else if pause_option == 0 {
                    std::process::exit(0)
                }
            }
        } else if game_state == "Playing" {
            if hitstop > 0.0 {
                hitstop -= get_frame_time();
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.00, 1.00, 1.00, 0.25));
            }

            if is_key_pressed(KeyCode::Escape) {game_state = "Paused"; pause_option = 2}

            let mut spawned_balls: Vec<Ball> = Vec::new();

            for ball in &mut balls {
                ball.collision(&player_paddle);
                ball.collision(&bot_paddle);
                if hitstop <= 0.0 {ball.update(get_frame_time())};

                let score = ball.score_detection();
                if score != 0.0 {
                    if score == 1.0 {
                        player_score += 1.0;
                    } else {
                        bot_score += 1.0;
                    }
                    spawned_balls.push(Ball::new());
                    spawned_balls.first_mut().unwrap().velocity.0 *= -score;
                    } else {
                        ball.draw();
                    }
                }

            balls.retain(|ball| ball.position.0 - ball.radius >= 0.0 && ball.position.0 + ball.radius <= screen_width());
            balls.extend(spawned_balls);

            if hitstop <= 0.0 {if let Some(target_ball) = balls.first_mut() {
                player_paddle.update(get_frame_time(), target_ball, &mut hitstop, &parry_sound);
                bot_paddle.update(get_frame_time(), target_ball, &mut hitstop, &parry_sound);
            }}

            draw_text(&(player_score as i32).to_string(), 350.0, 80.0, 70.0, WHITE);
            draw_text(&(bot_score as i32).to_string(), 610.0, 80.0, 70.0, WHITE);

            player_paddle.draw();
            bot_paddle.draw();

            if player_score >= 7.0 || bot_score >= 7.0 {game_state = "EndScreen"}
        }

        next_frame().await
    }
}