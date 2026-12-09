use winit::{
    error::EventLoopError,
    event_loop::{ControlFlow, EventLoop},
};

use crate::{bridge::Bridge, builder::WindowBuilder, handler::WindowHandler};

pub mod bridge;
pub mod builder;
pub mod handler;

pub fn run(builder: WindowBuilder, handler: &mut dyn WindowHandler) -> Result<(), EventLoopError> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut bridge = Bridge::new(builder, handler);
    // Bridge holds a &mut handler so that the user can use non-'static handlers (otherwise — Box<dyn WindowHandler>)
    event_loop.run_app(&mut bridge)
}
