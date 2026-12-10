/*
    Collision Response Problem:
    flip velocity only when ball is moving toward player or enemy by testing
    direction (negative towards player, positive towards enemy). this solves repeated
    collision problem.  after the velocity flip, reset ball position to be outside
    of enemy or player with BALL_RADIUS and EPSILON calculation.
*/

use egor::{
    app::{App, FrameContext},
    input::KeyCode,
    math::Vec2,
    render::{Color, Graphics},
    time::FrameTimer,
};
use fastrand;
use std::fmt::NumBuffer;

const WINDOW_WIDTH: u32 = 640;
const WINDOW_HEIGHT: u32 = 480;

//for floating point inaccuracy during collision response
const EPSILON: f32 = 0.01f32;

#[derive(Debug)]
struct Ball {
    pos: Vec2,
    radius: f32,
    velocity: Vec2,
    color: Color,
}
impl Ball {
    const DEFAULT_VELOCITY_X: f32 = 300.0f32;
    const INCREASED_VELOCITY_FACTOR: f32 = 1.10f32;
    const RADIUS: f32 = 10.0f32;

    fn new() -> Self {
        Ball {
            pos: Vec2 {
                x: Player::WIDTH as f32,
                y: (WINDOW_HEIGHT / 2) as f32,
            },
            velocity: Vec2 {
                x: Self::DEFAULT_VELOCITY_X,
                y: 0.0f32,
            },
            radius: Self::RADIUS,
            color: Color::RED,
        }
    }
    fn draw(&self, ctx: &mut FrameContext) {
        ctx.gfx
            .polygon()
            .radius(self.radius)
            .segments(256)
            .color(self.color)
            .at(self.pos);
    }
    fn move_position(
        &mut self,
        player: &mut Player,
        enemy: &mut Enemy,
        dt: &FrameTimer,
        hit_counter: &mut u32,
    ) {
        self.pos += self.velocity * dt.delta;

        self.handle_collisions(&player, &enemy, hit_counter);

        //when ball goes out-of-bounds:
        if self.pos.x < WINDOW_WIDTH as f32 * -0.1f32 || self.pos.x > WINDOW_WIDTH as f32 * 1.1f32 {
            //reset ball to middle of screen
            self.pos.x = WINDOW_WIDTH as f32 / 2.0f32;
            self.pos.y = WINDOW_HEIGHT as f32 / 2.0f32;
            //new trajectory and default velocity
            self.randomize_starting_trajectory();
            self.velocity.x = Self::DEFAULT_VELOCITY_X;
            //reset paddles to middle
            player.pos.y = WINDOW_HEIGHT as f32 / 2.0f32 - Player::HEIGHT as f32 / 2.0f32;
            enemy.pos.y = WINDOW_HEIGHT as f32 / 2.0f32 - Player::HEIGHT as f32 / 2.0f32;

            *hit_counter = 0;
        }
    }
    fn randomize_starting_trajectory(&mut self) {
        self.velocity.y = fastrand::i8(-50..50) as f32;
    }
    fn handle_collisions(&mut self, player: &Player, enemy: &Enemy, hit_counter: &mut u32) {
        let ball_left = self.pos.x - self.radius;
        let ball_right = self.pos.x + self.radius;
        let ball_top = self.pos.y - self.radius;
        let ball_bottom = self.pos.y + self.radius;

        // left paddle (player): only if ball is moving left
        let player_right = player.pos.x + Player::WIDTH as f32;
        if self.velocity.x < 0.0
            && ball_left < player_right
            && ball_right > player.pos.x
            && ball_bottom > player.pos.y
            && ball_top < player.pos.y + Player::HEIGHT as f32
        {
            self.velocity.x = -self.velocity.x;
            self.pos.x = player_right + self.radius + EPSILON;

            self.velocity *= Self::INCREASED_VELOCITY_FACTOR;

            *hit_counter += 1;
        }

        // right paddle (enemy): only if ball is moving right
        let enemy_right = enemy.pos.x + Enemy::WIDTH as f32;
        if self.velocity.x > 0.0
            && ball_right > enemy.pos.x
            && ball_left < enemy_right
            && ball_bottom > enemy.pos.y
            && ball_top < enemy.pos.y + Enemy::HEIGHT as f32
        {
            self.velocity.x = -self.velocity.x;
            self.pos.x = enemy.pos.x - self.radius - EPSILON;

            *hit_counter += 1;
        }

        // top/bottom walls, direction-aware
        if ball_top <= 0.0f32 && self.velocity.y < 0.0f32 {
            self.velocity.y = -self.velocity.y;
            self.pos.y = self.radius;
        }
        if ball_bottom >= WINDOW_HEIGHT as f32 && self.velocity.y > 0.0f32 {
            self.velocity.y = -self.velocity.y;
            self.pos.y = WINDOW_HEIGHT as f32 - self.radius;
        }
    }
}

struct Player {
    pos: Vec2,
    size: Vec2,
    velocity: f32,
    color: Color,
}
impl Player {
    const WIDTH: u32 = 20;
    const HEIGHT: u32 = 40;
    fn new() -> Self {
        Self {
            pos: Vec2 {
                x: 1.0f32,
                y: (WINDOW_HEIGHT / 2 - Self::HEIGHT / 2) as f32,
            },
            size: Vec2 {
                x: Self::WIDTH as f32,
                y: Self::HEIGHT as f32,
            },
            velocity: 200.0f32,
            color: Color::GREEN,
        }
    }
    fn draw(&self, ctx: &mut FrameContext) {
        ctx.gfx
            .rect()
            .at(self.pos)
            .size(self.size)
            .color(self.color);
    }
    fn move_position(&mut self, ctx: &mut FrameContext) {
        if ctx.input.key_held(KeyCode::KeyA) {
            self.pos.y -= self.velocity * ctx.timer.delta;
        }
        if ctx.input.key_held(KeyCode::KeyD) {
            self.pos.y += self.velocity * ctx.timer.delta;
        }
        self.pos.y = self
            .pos
            .y
            .clamp(0.0f32, (WINDOW_HEIGHT - Self::HEIGHT) as f32);
    }
}

struct Enemy {
    pos: Vec2,
    size: Vec2,
    velocity: f32,
    color: Color,
}
impl Enemy {
    const WIDTH: u32 = 20;
    const HEIGHT: u32 = 40;
    fn new() -> Self {
        Self {
            pos: Vec2 {
                x: (WINDOW_WIDTH - Self::WIDTH - 1) as f32,
                y: (WINDOW_HEIGHT / 2 - Self::HEIGHT / 2) as f32,
            },
            size: Vec2 {
                x: Self::WIDTH as f32,
                y: Self::HEIGHT as f32,
            },
            velocity: 200.0f32,
            color: Color::GREEN,
        }
    }
    fn draw(&self, ctx: &mut FrameContext) {
        ctx.gfx
            .rect()
            .at(self.pos)
            .size(self.size)
            .color(self.color);
    }
    fn move_position(&mut self, ctx: &mut FrameContext) {
        if ctx.input.key_held(KeyCode::KeyL) {
            self.pos.y -= self.velocity * ctx.timer.delta;
        }
        if ctx.input.key_held(KeyCode::KeyJ) {
            self.pos.y += self.velocity * ctx.timer.delta;
        }
        self.pos.y = self
            .pos
            .y
            .clamp(0.0f32, (WINDOW_HEIGHT - Self::HEIGHT) as f32);
    }
}

fn draw_debug_lines(gfx: &mut Graphics) {
    gfx.polyline().points(&[
        Vec2 {
            x: (WINDOW_WIDTH / 2) as f32,
            y: 0.0f32,
        },
        Vec2 {
            x: (WINDOW_WIDTH / 2) as f32,
            y: WINDOW_HEIGHT as f32,
        },
    ]);
    gfx.polyline().points(&[
        Vec2 {
            x: 0.0f32,
            y: (WINDOW_HEIGHT / 2) as f32,
        },
        Vec2 {
            x: WINDOW_WIDTH as f32,
            y: (WINDOW_HEIGHT / 2) as f32,
        },
    ]);
}
fn draw_score_counter_and_fps(
    ctx: &mut FrameContext,
    hit_counter: &mut u32,
    hit_counter_buffer: &mut NumBuffer<u32>,
    fps_text: &str,
    fps_buffer: &mut NumBuffer<u32>,
) {
    ctx.gfx
        .text(hit_counter.format_into(hit_counter_buffer))
        .color(Color::RED);
    ctx.gfx
        .text(fps_text)
        .at(Vec2 {
            x: WINDOW_WIDTH as f32 * 0.90f32,
            y: 10.0f32,
        })
        .color(Color::RED);
    ctx.gfx
        .text(ctx.timer.fps.format_into(fps_buffer))
        .at(Vec2 {
            x: WINDOW_WIDTH as f32 - 25.0f32,
            y: 10.0f32,
        })
        .color(Color::RED);
}

fn main() {
    let mut ball = Ball::new();
    ball.randomize_starting_trajectory();
    let mut player = Player::new();
    let mut enemy = Enemy::new();
    let mut paused = false;
    let mut hit_counter = 0;
    let mut hit_counter_buffer = NumBuffer::<u32>::new();
    let mut fps_buffer = NumBuffer::<u32>::new();
    let fps_text = "FPS";
    App::new()
        .window_size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .decorations(false)
        .run(move |ctx| {
            if ctx.input.key_pressed(KeyCode::KeyP) {
                paused = !paused;
            }
            if !paused {
                player.move_position(ctx);
                enemy.move_position(ctx);
                ball.move_position(&mut player, &mut enemy, &ctx.timer, &mut hit_counter);
            }
            ball.draw(ctx);
            enemy.draw(ctx);
            player.draw(ctx);
            draw_score_counter_and_fps(
                ctx,
                &mut hit_counter,
                &mut hit_counter_buffer,
                fps_text,
                &mut fps_buffer,
            );
        });
}
