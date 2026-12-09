use winit::keyboard::Key;

use crate::bridge::LoWindow;

pub trait WindowHandler {
    fn on_redraw(&mut self, _window: &LoWindow) {}
    fn on_resize(&mut self, _window: &LoWindow, _width: u32, _height: u32) {}
    fn on_key(&mut self, _window: &LoWindow, _key: Key, _pressed: bool) {}
    fn on_close_request(&mut self, _window: &LoWindow) -> bool {
        true
    } // true = exit
}
