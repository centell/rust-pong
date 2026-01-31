use macroquad::prelude::*;

struct Paddle {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

struct Ball {
    x: f32,
    y: f32,
    radius: f32,
    vx: f32, // x 방향 속도 (velocity x)
    vy: f32, // y 방향 속도 (velocity y)
}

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
        x: 50.0,
        y: 200.0,
        width: 20.0,
        height: 100.0,
    };

    let mut enemy_paddle = Paddle {
        x: screen_width() - 50.0 - 20.0,
        y: 200.0,
        width: 20.0,
        height: 100.0,
    };

    let mut ball = Ball {
        x: 400.0, // 화면 중앙쯤
        y: 300.0,
        radius: 10.0,
        vx: 4.0, // 오른쪽으로 이동
        vy: 3.0, // 아래로 이동
    };

    loop {
        clear_background(BLACK);
        match game_state {
            GameState::Playing => {
                /* Paddle */
                // 키 입력 처리
                if is_key_down(KeyCode::W) {
                    paddle.y -= 5.0;
                }
                if is_key_down(KeyCode::S) {
                    paddle.y += 5.0;
                }

                // 경계 체크
                if paddle.y < 0.0 {
                    paddle.y = 0.0;
                }
                if paddle.y > screen_height() - paddle.height {
                    paddle.y = screen_height() - paddle.height;
                }

                // 적 패들 이동
                let enemy_center = enemy_paddle.y + enemy_paddle.height / 2.0;
                if ball.y < enemy_center {
                    enemy_paddle.y -= 3.0; // 위로
                }
                if ball.y > enemy_center {
                    enemy_paddle.y += 3.0; // 아래로
                }

                // enemy paddle 경계 체크
                if enemy_paddle.y < 0.0 {
                    enemy_paddle.y = 0.0;
                }
                if enemy_paddle.y > screen_height() - enemy_paddle.height {
                    enemy_paddle.y = screen_height() - enemy_paddle.height
                }

                /* ball */
                ball.x += ball.vx;
                ball.y += ball.vy;

                // 위/아래 벽 반사
                if ball.y - ball.radius < 0.0 {
                    ball.y = ball.radius;
                    ball.vy = -ball.vy;
                }
                if ball.y + ball.radius > screen_height() {
                    ball.y = screen_height() - ball.radius;
                    ball.vy = -ball.vy;
                }

                // 왼쪽 벽: 상대 득점
                if ball.x - ball.radius < 0.0 {
                    enemy_score += 1;
                    if enemy_score >= 5 {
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
                    if player_score >= 5 {
                        game_state = GameState::GameOver;
                        winner = String::from("Player");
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

                // 충돌
                // 패들과 충돌 체크
                if ball.x - ball.radius < paddle.x + paddle.width   // 공 왼쪽이 패들 오른쪽에 닿음
                    && ball.x > paddle.x                             // 공이 패들 왼쪽을 지나치진 않음
                    && ball.y > paddle.y                             // 공이 패들 위쪽보다 아래
                    && ball.y < paddle.y + paddle.height
                // 공이 패들 아래쪽보다 위
                {
                    ball.x = paddle.x + paddle.width + ball.radius; // 공 위치 보정
                    ball.vx = -ball.vx; // 반사
                }

                // 적 패들과 충돌 체크
                if ball.x + ball.radius > enemy_paddle.x              // 공 오른쪽이 패들 왼쪽에 닿음
                    && ball.x < enemy_paddle.x + enemy_paddle.width   // 공이 패들 오른쪽을 지나치진 않음
                    && ball.y > enemy_paddle.y                        // 공이 패들 범위 안에 있음 (세로)
                    && ball.y < enemy_paddle.y + enemy_paddle.height
                {
                    ball.x = enemy_paddle.x - ball.radius; // 공 위치 보정
                    ball.vx = -ball.vx; // 반사
                }

                draw_rectangle(paddle.x, paddle.y, paddle.width, paddle.height, WHITE);
                draw_rectangle(
                    enemy_paddle.x,
                    enemy_paddle.y,
                    enemy_paddle.width,
                    enemy_paddle.height,
                    WHITE,
                );
                draw_circle(ball.x, ball.y, ball.radius, YELLOW);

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
