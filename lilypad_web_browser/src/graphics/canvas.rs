// maow
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform, Mask, FillRule};
use std::rc::Rc;

pub struct StateSnapshot{
    transform: Transform,
    clip: Option<Rc<Mask>>,
}

pub struct Canvas {
    pixmap: Pixmap,
    transform: Transform,
    clip: Option<Rc<Mask>>,
    prev_state: Vec<StateSnapshot>,
}

impl Canvas{
    pub fn new(w: u32, h: u32) -> Self{
        Self{
            pixmap: Pixmap::new(w, h).unwrap(),
            transform: Transform::default(),
            clip: None,
            prev_state: vec![],
        }
    }
    pub fn pixmap(&self) -> &Pixmap{
        &self.pixmap
    }
    pub fn width(&self) -> u32{
        self.pixmap.width()
    }
    pub fn height(&self) -> u32{
        self.pixmap.height()
    }

    pub fn resize(&mut self, w: u32, h: u32){
        let mut resize = false;
        if self.pixmap.width() != w && w > 0 && h > 0{
            resize = true;
        }
        if self.pixmap.height() != h && w > 0 && h > 0{
            resize = true;
        }
        if resize{
            let new = Pixmap::new(w, h).unwrap();
            self.pixmap = new;
            self.clear();
            self.clip = None;
            self.prev_state.clear();
        }
    }

   
    pub fn save(&mut self){
        self.prev_state.push(StateSnapshot{transform: self.transform, clip: self.clip.clone()});
    }
    pub fn restore(&mut self){
        if !self.prev_state.is_empty(){
            let prev = self.prev_state.pop().unwrap();
            self.transform = prev.transform;
            self.clip = prev.clip; 
        }
    }
    pub fn reset_transform(&mut self){
        self.transform = Transform::identity();
    }

    pub fn clip_rect(&mut self, x: f32, y: f32, w: f32, h: f32) -> (){
        let Some(rect) = Rect::from_xywh(x, y, w, h) else{
            return;
        };
        let path = PathBuilder::from_rect(rect);
        match &mut self.clip{
            Some(existing) =>{
                let next = Rc::make_mut(existing);
                next.intersect_path(&path, FillRule::Winding, true, self.transform);
            }
            None => {
                let Some(mut mask) = Mask::new(
                    self.pixmap.width(), 
                    self.pixmap.height(),
                ) else { 
                    return;
                };
                mask.fill_path(
                    &path,
                    FillRule::Winding,
                    true,
                    self.transform,
                );
                self.clip = Some(Rc::new(mask));
            }
        }   
    }
    
    pub fn translate(&mut self, x: f32, y: f32){
        let base = self.transform;
        self.transform = base.pre_translate(x, y);
    }
    pub fn scale(&mut self, x: f32, y: f32){
        let base = self.transform;
        self.transform = base.pre_scale(x, y);
    }
    pub fn rotate(&mut self, a: f32){
        let base = self.transform;
        self.transform = base.pre_rotate(a);
    }

    pub fn clear_color(&mut self, r: u8, g: u8, b: u8, a: u8){
        self.pixmap.fill(Color::from_rgba8(r, g, b, a));
    }
    pub fn clear(&mut self){
        self.pixmap.fill(Color::WHITE);
    }

    fn paint(color: Color) -> Paint<'static>{
        let mut paint = Paint::default();
        paint.set_color(color);
        paint
    }

    pub fn fill_path(&mut self, path: &tiny_skia::Path, color: Color){
        let paint = Self::paint(color);
        self.pixmap.fill_path(path, &paint, tiny_skia::FillRule::Winding, self.transform, self.clip.as_deref()); 
    }
    pub fn stroke_path(&mut self, path: &tiny_skia::Path, color: Color, stroke: &Stroke){
        let paint = Self::paint(color);
        self.pixmap.stroke_path(path, &paint, stroke, self.transform, self.clip.as_deref());
    }

    pub fn draw_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color){
        let mut paint = Paint::default();
        paint.set_color(color);
        let Some(rect) = Rect::from_xywh(x, y, w, h) else { return };
        self.pixmap.fill_rect(rect, &paint, self.transform, self.clip.as_deref());
    }
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color, stroke: &Stroke){
        let Some(rect) = Rect::from_xywh(x, y, w, h) else { return };
        let path = PathBuilder::from_rect(rect);
        self.stroke_path(&path, color, stroke);
    }
    pub fn draw_line(&mut self, x: f32, y: f32, x2: f32, y2: f32, color: Color, stroke: &Stroke){
        let mut path = PathBuilder::new();
        path.move_to(x, y);
        path.line_to(x2, y2);
        let Some(path) = path.finish() else { return };
        self.stroke_path(&path, color, stroke);
    }
    pub fn draw_circle(&mut self, cx: f32, cy: f32, radius: f32, color: Color){
        let mut paint = Paint::default();
        paint.set_color(color);
        let Some(path) = PathBuilder::from_circle(cx, cy, radius) else { return };
        self.pixmap.fill_path(&path, &paint, tiny_skia::FillRule::Winding, self.transform, self.clip.as_deref());
    }
    pub fn stroke_circle(&mut self, cx: f32, cy: f32, radius: f32, color: Color, stroke: &Stroke){
        let Some(path) = PathBuilder::from_circle(cx, cy, radius) else { return };
        self.stroke_path(&path, color, stroke);
    }
    pub fn draw_oval(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color){
        let mut paint = Paint::default();
        paint.set_color(color);
        let Some(rect) = Rect::from_xywh(x, y, w, h) else { return };
        let Some(path) = PathBuilder::from_oval(rect) else { return };
        self.pixmap.fill_path(&path, &paint, tiny_skia::FillRule::Winding, self.transform, self.clip.as_deref());
    }
    pub fn stroke_oval(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color, stroke: &Stroke){
        let Some(rect) = Rect::from_xywh(x, y, w, h) else { return };
        let Some(path) = PathBuilder::from_oval(rect) else { return };
        self.stroke_path(&path, color, stroke);
    }
    
}

