use winit::{event::MouseButton, keyboard::PhysicalKey};

use crate::bridge::LoWindow;

pub trait WindowHandler {
    fn on_init(&mut self, _window: &LoWindow) {}
    fn on_redraw(&mut self, _window: &LoWindow) {}
    fn on_resize(&mut self, _window: &LoWindow, _width: u32, _height: u32) {}
    fn on_key(&mut self, _window: &LoWindow, _key: PhysicalKey, _pressed: bool) {}
    fn on_mouse_move(&mut self, _window: &LoWindow, _x: f64, _y: f64) {}
    fn on_scroll(&mut self, _window: &LoWindow, _dx: f64, _dy: f64) {}
    fn on_mouse_button(&mut self, _window: &LoWindow, _button: MouseButton, _pressed: bool) {}
    fn on_close_request(&mut self, _window: &LoWindow) -> bool {
        true
    } // true = exit
}
