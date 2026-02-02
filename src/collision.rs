use crate::ball::Ball;
use crate::paddle::Paddle;

pub fn check_ball_paddle(ball: &Ball, paddle: &Paddle) -> bool {
    ball.x + ball.radius > paddle.x
        && ball.x - ball.radius < paddle.x + paddle.width
        && ball.y >= paddle.y
        && ball.y <= paddle.y + paddle.height
}
