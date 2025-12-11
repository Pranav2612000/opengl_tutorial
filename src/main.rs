use glwindow::event::{KeyEvent, WindowEvent};
use glwindow::keyboard::Key;
use glwindow::keyboard::NamedKey::Escape;
use glwindow::AppControl;
use std::error::Error;
use std::ffi::CString;

pub struct State {}
pub struct Renderer {
    gl: gl::Gl,
}

impl glwindow::AppRenderer for Renderer {
    type AppState = State;
    fn new<D: glwindow::GlDisplay>(gl_display: &D) -> Self {
        let gl = gl::Gl::load_with(|symbol| {
            let symbol = CString::new(symbol).unwrap();
            gl_display.get_proc_address(symbol.as_c_str()).cast()
        });
        Renderer { gl }
    }
    fn draw(&self, _app_state: &mut State) {
        unsafe {
            self.gl.ClearColor(0.2, 0.1, 0.2, 0.9);
            self.gl.Clear(gl::COLOR_BUFFER_BIT);
        }
    }

    fn resize(&mut self, width: i32, height: i32) {
        unsafe {
            self.gl.Viewport(0, 0, width, height);
        }
    }
}

pub mod gl {
    #![allow(clippy::all)]
    include!(concat!(env!("OUT_DIR"), "/gl_bindings.rs"));
    pub use Gles2 as Gl;
}

fn handle_event(_app_state: &mut State, event: WindowEvent) -> Result<AppControl, Box<dyn Error>> {
    let exit = {
        match event {
            WindowEvent::CloseRequested => true,
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key: Key::Named(Escape),
                        ..
                    },
                ..
            } => true,
            _ => false,
        }
    };

    if exit {
        Ok(AppControl::Exit)
    } else {
        Ok(AppControl::Continue)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let app_state = State {};
    glwindow::Window::<_, _, Renderer>::new().run(app_state, handle_event as glwindow::HandleFn<_>)
}
