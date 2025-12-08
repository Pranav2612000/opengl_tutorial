use glwindow::event::WindowEvent;
use glwindow::AppControl;
use std::error::Error;
pub struct State {}
pub struct Renderer {}

impl glwindow::AppRenderer for Renderer {
    type AppState = State;
    fn new<D: glwindow::GlDisplay>(_gl_display: &D) -> Self {
        Renderer {}
    }
    fn draw(&self, _app_state: &mut State) {}
}

fn handle_event(_app_state: &mut State, event: WindowEvent) -> Result<AppControl, Box<dyn Error>> {
    if let WindowEvent::CloseRequested = event {
        Ok(AppControl::Exit)
    } else {
        Ok(AppControl::Continue)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let app_state = State {};
    glwindow::Window::<_, _, Renderer>::new().run(app_state, handle_event as glwindow::HandleFn<_>)
}
