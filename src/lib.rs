mod graphics;

use graphics::GraphicState;
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

//public sturcture that a game is going to configure
pub struct GaEng {
    pub title: String,
    pub width: u32,  //0 to 4,294,967,295
    pub height: u32, //0 to 4,294,967,295
}

//structure that handle the window lifetime
struct AppWindow {
    config: GaEng,
    window: Option<Arc<Window>>,
    graphics: Option<GraphicState>,
}

impl GaEng {
    //constructor -> struct Eng
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        Self {
            title: title.to_string(),
            width,
            height,
        }
    }

    //starts the operating system's main loop
    pub fn start(self) {
        let event_loop = EventLoop::new().expect("EventLoop can not be created");

        //Poll makes the loop runs continuously without clics (this is good for 60 FPS or even more)
        event_loop.set_control_flow(ControlFlow::Poll);

        let mut app = AppWindow {
            config: self,
            window: None,
            graphics: None,
        };

        event_loop
            .run_app(&mut app)
            .expect("Error running the engine");
    }
}

//Trait implementation: ApplicationHandler from winit for the AppWindow structure
impl ApplicationHandler for AppWindow {
    //it runs when the application starts and the system is ready to create windows
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attribute = Window::default_attributes()
                .with_title(&self.config.title)
                .with_inner_size(winit::dpi::LogicalSize::new(
                    self.config.width,
                    self.config.height,
                ));

            let window_created = Arc::new(
                event_loop
                    .create_window(attribute)
                    .expect("window can not be created"),
            );

            let graphic_state = pollster::block_on(GraphicState::new(window_created.clone()));

            self.window = Some(window_created);
            self.graphics = Some(graphic_state);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("Shutting down the engine safely");
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(graphics) = &mut self.graphics {
                    graphics.resize(new_size);
                }
            }
            WindowEvent::RedrawRequested => {
                if let (Some(window), Some(graphics)) = (&self.window, &mut self.graphics) {
                    graphics.render();
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
