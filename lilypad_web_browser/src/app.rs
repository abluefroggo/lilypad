// meow
use std::num::NonZeroU32;
use std::rc::Rc;

use softbuffer::{Context, Surface};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::graphics::canvas::Canvas;

pub struct App {
    window: Option<Rc<Window>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    context: Option<Context<Rc<Window>>>,
    canvas: Canvas,
}

impl Default for App{
    fn default() -> Self {
        Self{
            window: None,
            surface: None,
            context: None,
            canvas: Canvas::new(1, 1),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some(){
            return;
        }
        let window = Rc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("Lilypad"))
                .unwrap()
        );

        let context = Context::new(window.clone()).unwrap();

        let surface = Surface::new(
            &context,
            window.clone(),
        ).unwrap();

        self.context = Some(context);
        self.surface = Some(surface);
        self.window = Some(window.clone());
        window.request_redraw();
        
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("Close button pressed, stopping");
                event_loop.exit();
            }
            WindowEvent::Resized(s) => {
                if let Some (surface) = &mut self.surface {
                    if s.width > 0 && s.height > 0{
                        surface.resize(
                            NonZeroU32::new(s.width).unwrap(),
                            NonZeroU32::new(s.height).unwrap(),
                        ).unwrap();
                        self.canvas.resize(s.width, s.height);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.render();
            }
            _ => {}
        }
    }
}

impl App {
    fn render(&mut self){
        let window = self.window.as_ref().unwrap();
        let surface = self.surface.as_mut().unwrap();

        let size = window.inner_size();

        if size.width == 0 || size.height == 0{
            return;
        }

        if size.width != self.canvas.width() || size.height != self.canvas.height(){
            surface.resize(NonZeroU32::new(size.width).unwrap(), NonZeroU32::new(size.height).unwrap()).unwrap();
            self.canvas.resize(size.width, size.height);
        }
        self.canvas.clear_color(25, 25, 25, 255);
        self.canvas.reset_transform();

        self.canvas.save();
        self.canvas.clip_rect(50.0, 50.0, 150.0, 150.0);

        self.canvas.draw_rect(0.0, 0.0, 300.0, 300.0, tiny_skia::Color::from_rgba8(255, 0, 0, 255));
        self.canvas.restore();

        self.canvas.save();
        self.canvas.clip_rect(250.0, 50.0, 150.0, 150.0);
        self.canvas.clip_rect(300.0, 100.0, 150.0, 150.0);
        self.canvas.draw_rect(200.0, 0.0, 300.0, 300.0, tiny_skia::Color::from_rgba8(0, 255, 0, 255));
        self.canvas.restore();

        self.canvas.save();
        self.canvas.clip_rect(450.0, 50.0, 100.0, 100.0);
        self.canvas.draw_rect(400.0, 0.0, 200.0, 200.0, tiny_skia::Color::from_rgba8(0, 0, 255, 255));
        self.canvas.restore();
        self.canvas.draw_rect(450.0, 200.0, 100.0, 100.0, tiny_skia::Color::WHITE);


        let mut buffer = surface.buffer_mut().unwrap();
        
        let pixels = self.canvas.pixmap().pixels();

        for (index, pixel) in pixels.iter().enumerate(){
            let r = pixel.red();
            let g = pixel.green();
            let b = pixel.blue();

            buffer[index] =
                ((r as u32) << 16) | 
                ((g as u32) << 8) |
                (b as u32);
            }
        buffer.present().unwrap();


    }
}

