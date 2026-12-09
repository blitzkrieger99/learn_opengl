use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use crate::{builder::WindowBuilder, handler::WindowHandler};

pub struct Bridge<'handler> {
    builder: WindowBuilder,
    handler: &'handler mut dyn WindowHandler,
    window: Option<Arc<Window>>,
    id: Option<WindowId>,
}

impl<'handler> Bridge<'handler> {
    pub fn new(builder: WindowBuilder, handler: &'handler mut dyn WindowHandler) -> Self {
        Self {
            builder,
            handler,
            window: None,
            id: None,
        }
    }

    pub fn builder(&self) -> &WindowBuilder {
        &self.builder
    }

    pub fn handler(&self) -> &dyn WindowHandler {
        self.handler
    }

    pub fn handler_mut(&mut self) -> &mut dyn WindowHandler {
        self.handler
    }

    pub fn window(&self) -> Option<Arc<Window>> {
        self.window.clone()
    }

    pub fn id(&self) -> Option<WindowId> {
        self.id
    }
}

impl ApplicationHandler for Bridge<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(self.builder.title())
            .with_inner_size(LogicalSize::new(
                self.builder.size().0 as f64,
                self.builder.size().1 as f64,
            ))
            .with_resizable(self.builder.resizable());
        match event_loop.create_window(attributes) {
            Ok(window) => {
                self.id = Some(window.id());
                window.request_redraw();
                self.window = Some(Arc::new(window));
            }
            Err(e) => {
                eprintln!("Cannot create window: {e}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref() else {
            return;
        };

        if window.id() != window_id {
            return;
        }

        let window = LoWindow {
            window: window.clone(),
        };

        match event {
            WindowEvent::CloseRequested => {
                if self.handler.on_close_request(&window) {
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(size) => self.handler.on_resize(&window, size.width, size.height),
            WindowEvent::RedrawRequested => self.handler.on_redraw(&window),
            WindowEvent::KeyboardInput { event, .. } => self.handler.on_key(
                &window,
                event.logical_key,
                event.state == ElementState::Pressed,
            ),
            _ => {}
        }
    }
}

pub struct LoWindow {
    window: Arc<Window>,
}
impl LoWindow {
    pub fn id(&self) -> WindowId {
        self.window.id()
    }
    pub fn size(&self) -> (u32, u32) {
        let s = self.window.inner_size();
        (s.width, s.height)
    }
    pub fn request_redraw(&self) {
        self.window.request_redraw()
    }
}
