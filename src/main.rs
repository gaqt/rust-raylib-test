use std::{ffi::CString, ops, str::FromStr};

use bindings::{
    BeginDrawing, ClearBackground, CloseWindow, Color, DrawCircleV, DrawFPS, EndDrawing, InitWindow, SetTargetFPS, Vector2, WindowShouldClose
};
pub mod bindings;

impl ops::Add<Vector2> for Vector2 {
    type Output = Vector2;

    fn add(self, rhs: Vector2) -> Self::Output {
        Vector2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

struct Ball {
    pub pos: Vector2,
    pub vel: Vector2,
    pub radius: f32,
}

impl Ball {
    fn tick(self: &mut Ball) {
        self.pos = self.pos + self.vel;

        if self.pos.x > 600f32 - self.radius {
            self.pos.x = 600f32 - self.radius;
            self.vel.x = -self.vel.x;
        } else if self.pos.x < 0f32 + self.radius {
            self.pos.x = 0f32 + self.radius;
            self.vel.x = -self.vel.x;
        }

        if self.pos.y > 600f32 - self.radius {
            self.pos.y = 600f32 - self.radius;
            self.vel.y = -self.vel.y;
        } else if self.pos.y < 0f32 + self.radius {
            self.pos.y = 0f32 + self.radius;
            self.vel.y = -self.vel.y;
        }
    }
}

fn main() {
    unsafe {
        InitWindow(
            600,
            600,
            CString::from_str("Hello World").unwrap().as_ptr(),
        );
        SetTargetFPS(60);
    }

    let mut ball = Ball {
        pos: Vector2 {
            x: 300f32,
            y: 300f32,
        },
        vel: Vector2 { x: 10f32, y: 6f32 },
        radius: 30f32,
    };

    const BALL_COLOR: Color = Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };

    const BACKGROUND: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };

    while unsafe { !WindowShouldClose() } {
        ball.tick();

        unsafe {
            BeginDrawing();
            ClearBackground(BACKGROUND);
            DrawFPS(30, 30);
            DrawCircleV(ball.pos, ball.radius, BALL_COLOR);
            EndDrawing();
        }
    }

    unsafe { CloseWindow() };
}
