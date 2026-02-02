mod ball;
mod collision;
mod config;
mod paddle;

use ball::Ball;
use collision::check_ball_paddle;
use config::*;
use macroquad::prelude::*;
use paddle::Paddle;

enum GameState {
    Playing,
    GameOver,
}

#[macroquad::main("Pong")]
async fn main() {
    let mut game_state = GameState::Playing;
    let mut winner = String::new(); // 승자 이름 저장

    let mut player_score = 0;
    let mut enemy_score = 0;

    let mut paddle = Paddle {
        x: PADDLE_MARGIN,
        y: PADDLE_INITIAL_Y,
        width: PADDLE_WIDTH,
        height: PADDLE_HEIGHT,
    };

    let mut enemy_paddle = Paddle {
        x: 0.0,
        y: PADDLE_INITIAL_Y,
        width: PADDLE_WIDTH,
        height: PADDLE_HEIGHT,
    };

    let mut ball = Ball {
        x: 0.0,
        y: 0.0,
        radius: BALL_RADIUS,
        vx: BALL_SPEED_X,
        vy: BALL_SPEED_Y,
    };

    let mut initialized = false;

    loop {
        clear_background(BLACK);
        match game_state {
            GameState::Playing => {
                // 첫 프레임에서 초기화
                if !initialized {
                    ball.reset();
                    initialized = true;
                }

                /* Paddle */
                // 키 입력 처리
                if is_key_down(KeyCode::W) {
                    paddle.move_up(PLAYER_SPEED);
                }
                if is_key_down(KeyCode::S) {
                    paddle.move_down(PLAYER_SPEED);
                }

                // 경계 체크
                paddle.clamp_to_screen();

                // 적 패들 x 위치 (화면 크기에 맞춤)
                enemy_paddle.x = screen_width() - 50.0 - enemy_paddle.width;

                // 적 패들 이동
                if ball.y < enemy_paddle.center_y() {
                    enemy_paddle.move_up(ENEMY_SPEED);
                }
                if ball.y > enemy_paddle.center_y() {
                    enemy_paddle.move_down(ENEMY_SPEED);
                }

                // enemy paddle 경계 체크
                enemy_paddle.clamp_to_screen();

                /* ball */
                ball.update();

                // 위/아래 벽 반사
                ball.y_wall_bounce();

                // 충돌
                // 패들과 충돌 체크
                if check_ball_paddle(&ball, &paddle)
                // 공이 패들 아래쪽보다 위
                {
                    ball.x = paddle.x + paddle.width + ball.radius; // 공 위치 보정
                    ball.bounce_x(); // 반사
                }

                // 적 패들과 충돌 체크
                if check_ball_paddle(&ball, &enemy_paddle) {
                    ball.x = enemy_paddle.x - ball.radius; // 공 위치 보정
                    ball.bounce_x(); // 반사
                }

                // 왼쪽 벽: 상대 득점
                if ball.x - ball.radius < 0.0 {
                    enemy_score += 1;
                    if enemy_score >= WIN_SCORE {
                        game_state = GameState::GameOver;
                        winner = String::from("Enemy");
                    }
                    ball.x = 400.0;
                    ball.y = 300.0;
                    ball.vx = if rand::gen_range(0, 2) == 0 {
                        4.0
                    } else {
                        -4.0
                    };
                    ball.vy = rand::gen_range(-3.0f32, 3.0f32);
                }

                // 오른쪽 벽: 플레이어 득점
                if ball.x + ball.radius > screen_width() {
                    player_score += 1;
                    if player_score >= WIN_SCORE {
                        game_state = GameState::GameOver;
                        winner = String::from("Player");
                    }
                    ball.reset();
                }

                paddle.draw();
                enemy_paddle.draw();
                ball.draw();

                // 점수 표시
                draw_text(
                    &format!("Player: {}", player_score),
                    20.0,
                    30.0,
                    30.0,
                    WHITE,
                );
                draw_text(
                    &format!("Enemy: {}", enemy_score),
                    screen_width() - 150.0,
                    30.0,
                    30.0,
                    WHITE,
                );
            }

            GameState::GameOver => {
                // R 키로 재시작
                if is_key_pressed(KeyCode::R) {
                    game_state = GameState::Playing;
                    player_score = 0;
                    enemy_score = 0;
                    ball.x = 400.0;
                    ball.y = 300.0;
                    ball.vx = 4.0;
                    ball.vy = 3.0;
                    paddle.y = 200.0;
                    enemy_paddle.y = 200.0;
                    winner = String::new();
                }

                // 게임 오버 화면
                draw_text(
                    &format!("{} Wins!", winner),
                    screen_width() / 2.0 - 100.0,
                    screen_height() / 2.0,
                    50.0,
                    WHITE,
                );
                draw_text(
                    "Press R to restart",
                    screen_width() / 2.0 - 120.0,
                    screen_height() / 2.0 + 50.0,
                    30.0,
                    GRAY,
                );
            }
        }
        next_frame().await
    }
}
