use ggez::graphics::Color;

/// Const version of `Color::from_rgb`
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

pub const ORE_COLOR: Color = rgb(200, 100, 50);
pub const ROCK_COLOR: Color = rgb(100, 100, 25);
pub const DELIVERY_POINT_COLOR: Color = rgb(20, 10, 160);
pub const BELT_COLOR: Color = rgb(70, 70, 70);
pub const MINER_COLOR: Color = rgb(70, 10, 20);
