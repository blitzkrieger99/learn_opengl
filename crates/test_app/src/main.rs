use lo_window::{bridge::LoWindow, builder::WindowBuilder, handler::WindowHandler};

struct MyGame;
impl WindowHandler for MyGame {
    fn on_redraw(&mut self, _win: &LoWindow) { /* рисуем */
    }
}

pub fn main() {
    lo_window::run(
        WindowBuilder::new("learn_opengl").with_size(1024, 768),
        &mut MyGame,
    )
    .unwrap();
}
