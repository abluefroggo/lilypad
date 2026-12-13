// maow
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

pub fn create_thingy(width: u32, height: u32) -> Pixmap {
    let mut paint = Paint::default();

    let mut pm = Pixmap::new(width, height).unwrap();
    pm.fill(Color::WHITE);

    let path = PathBuilder::from_rect(Rect::from_ltrb(10.0, 10.0, 200.0, 200.0).unwrap());

    let stroke = Stroke::default();
    paint.set_color_rgba8(69, 136, 111, 255);

    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    pm
}
