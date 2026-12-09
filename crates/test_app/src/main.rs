use lo_render::renderer::Renderer;
use lo_window::{bridge::LoWindow, builder::WindowBuilder, handler::WindowHandler};

struct MyGame {
    renderer: Option<Renderer>,
}

impl WindowHandler for MyGame {
    fn on_init(&mut self, window: &LoWindow) {
        self.renderer = Some(Renderer::new(window));
    }

    fn on_resize(&mut self, _window: &LoWindow, width: u32, height: u32) {
        if let Some(r) = &mut self.renderer {
            r.resize(width, height);
        }
    }

    fn on_redraw(&mut self, _window: &LoWindow) {
        if let Some(r) = &mut self.renderer {
            r.clear(0.1, 0.2, 0.3); // классический синий фон LearnOpenGL
        }
    }

    fn on_close_request(&mut self, _window: &LoWindow) -> bool {
        true
    }
}

pub fn main() {
    lo_window::run(
        WindowBuilder::new("learn_opengl").with_size(1024, 768),
        &mut MyGame { renderer: None },
    )
    .unwrap();
}
