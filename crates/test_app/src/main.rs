use lo_render::renderer::Renderer;
use lo_window::{bridge::LoWindow, builder::WindowBuilder, handler::WindowHandler};

struct MyGame {
    renderer: Option<Renderer>,
}

impl WindowHandler for MyGame {
    fn on_init(&mut self, win: &LoWindow) {
        self.renderer = Some(Renderer::new(win));
    }
    fn on_resize(&mut self, _win: &LoWindow, w: u32, h: u32) {
        if let Some(r) = &mut self.renderer {
            r.resize(w, h);
        }
    }
    fn on_redraw(&mut self, _win: &LoWindow) {
        if let Some(r) = &mut self.renderer {
            r.render([0.02, 0.02, 0.05]);
        }
    }
}

pub fn main() {
    lo_window::run(
        WindowBuilder::new("learn_opengl").with_size(1024, 768),
        &mut MyGame { renderer: None },
    )
    .unwrap();
}
