// maow
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

pub struct Canvas {
    pixmap: Pixmap,
    width: u32,
    height: u32,

}

impl Canvas{
    pub fn new(w: u32, h: u32) -> Self{
        Self{
            pixmap: Pixmap::new(w, h).unwrap(),
            width: w,
            height: h,
        }
    }
    pub fn pixmap(&self) -> &Pixmap{
        &self.pixmap
    }
    pub fn clear_color(&mut self, r: u8, g: u8, b: u8, a: u8){
        self.pixmap.fill(Color::from_rgba8(r, g, b, a));
    }
    pub fn draw_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color){
        let mut paint = Paint::default();
        paint.set_color(color);
        let rect = Rect::from_xywh(x, y, w, h).unwrap();
        self.pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color){
        let mut paint = Paint::default();
        paint.set_color(color);
        let path = PathBuilder::from_rect(Rect::from_xywh(x, y, w, h).unwrap());
        let stroke = Stroke::default();
        self.pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    pub fn draw_line(&mut self, x: f32, y: f32, x2: f32, y2: f32, w: f32, color: Color){
        let mut paint = Paint::default();
        paint.set_color(color);
        let mut path = PathBuilder::new();
        path.move_to(x, y);
        path.line_to(x2, y2);
        let path = path.finish().unwrap();
        let mut stroke = Stroke::default();
        stroke.width = w;
        self.pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

}

