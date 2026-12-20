//! Optional SDL2 + OpenGL desktop host. Enable with `desktop-sdl2-opengl`.

use crate::guit::{App, Event, FrameContext};
use sdl2::{event::Event as SdlEvent, keyboard::Keycode, video::GLProfile};
pub struct OpenGlHost {
    _sdl: sdl2::Sdl,
    _video: sdl2::VideoSubsystem,
    window: sdl2::video::Window,
    _context: sdl2::video::GLContext,
    events: sdl2::EventPump,
}
impl OpenGlHost {
    pub fn new(title: &str, width: u32, height: u32) -> Result<Self, String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;
        {
            let attr = video.gl_attr();
            attr.set_context_profile(GLProfile::Core);
            attr.set_context_version(3, 3);
            attr.set_double_buffer(true);
        }
        let window = video
            .window(title, width, height)
            .opengl()
            .resizable()
            .build()
            .map_err(|e| e.to_string())?;
        let context = window.gl_create_context().map_err(|e| e.to_string())?;
        gl::load_with(|name| video.gl_get_proc_address(name) as *const _);
        let events = sdl.event_pump()?;
        Ok(Self {
            _sdl: sdl,
            _video: video,
            window,
            _context: context,
            events,
        })
    }
    pub fn run<A: App>(&mut self, app: &mut A) {
        let mut frame = 0u64;
        let mut previous = std::time::Instant::now();
        'running: loop {
            for event in self.events.poll_iter() {
                match event {
                    SdlEvent::Quit { .. }
                    | SdlEvent::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    } => {
                        app.event(Event::Quit);
                        break 'running;
                    }
                    _ => {}
                }
            }
            let now = std::time::Instant::now();
            app.update(FrameContext {
                frame,
                delta: now.duration_since(previous),
            });
            previous = now;
            frame += 1;
            self.window.gl_swap_window();
        }
    }
}
