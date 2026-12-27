//! Seasonal illustrations in the 420 × 116 coordinate space of the preview.
//! Map repeated shapes into the current 12-row strip without retained images.
use super::*;
mod motifs;
mod ornament;
mod scenes;

type Point = (f32, f32);
struct Brush<'a> {
    art: &'a mut Art,
    origin: Point,
    // Uniform scale and rotation, composed when nesting a motif.
    axis: Point,
}
impl<'a> Brush<'a> {
    fn new(art: &'a mut Art) -> Self {
        Self {
            art,
            origin: (0., 0.),
            axis: (1., 0.),
        }
    }
    fn map(&self, (x, y): Point) -> Point {
        let (a, b) = self.axis;
        (self.origin.0 + a * x - b * y, self.origin.1 + b * x + a * y)
    }
    fn at(&mut self, x: f32, y: f32, k: f32, angle: f32) -> Brush<'_> {
        let (a, b) = self.axis;
        let axis = if angle == 0. {
            (a * k, b * k)
        } else {
            let (s, c) = angle.to_radians().sin_cos();
            ((a * c - b * s) * k, (a * s + b * c) * k)
        };
        Brush {
            origin: self.map((x, y)),
            axis,
            art: self.art,
        }
    }
    fn visible(&self, lo: f32, hi: f32) -> bool {
        let s = self.art.scale;
        (self.origin.1 + lo * self.axis.0) * s < self.art.bottom as f32 + 1.
            && (self.origin.1 + hi * self.axis.0) * s > self.art.top as f32 - 1.
    }
    fn path(&mut self, c: u32, points: &[Point]) {
        self.tint(c, points, 1.);
    }
    fn tint(&mut self, c: u32, points: &[Point], alpha: f32) {
        let mut out = [(0., 0.); 64];
        for (to, &p) in out.iter_mut().zip(points) {
            *to = self.map(p);
        }
        self.art.fill_alpha(c, &out[..points.len()], alpha);
    }
    fn rect(&mut self, c: u32, x: f32, y: f32, w: f32, h: f32) {
        self.path(c, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)])
    }
    fn oval(&mut self, c: u32, x: f32, y: f32, w: f32, h: f32) {
        let (cx, cy) = self.map((x, y));
        if w != h && self.axis.1 != 0. {
            let mut pts = [(0., 0.); 20];
            for (i, pt) in pts.iter_mut().enumerate() {
                let (s, b) = (i as f32 * std::f32::consts::TAU / 20.).sin_cos();
                *pt = (x + w * b, y + h * s);
            }
            self.path(c, &pts);
        } else {
            let k = if self.axis.1 == 0. {
                self.axis.0
            } else {
                self.axis.0.hypot(self.axis.1)
            };
            self.art.ellipse_at(cx, cy, w * k, h * k, |_, _| c);
        }
    }
    fn dot(&mut self, c: u32, x: f32, y: f32, r: f32) {
        self.oval(c, x, y, r, r);
    }
    fn glow(&mut self, c: u32, x: f32, y: f32, r: f32) {
        let (x, y) = self.map((x, y));
        let r = r * self.axis.0;
        self.art
            .ellipse_at(x, y, r, r, |t, bg| blend(bg, c, (1. - t) * 0.6));
    }
    fn line(&mut self, c: u32, w: f32, (x, y): Point, (u, v): Point) {
        let f = 0.5 * w / ((u - x).powi(2) + (v - y).powi(2)).sqrt().max(0.0001);
        let (a, b) = ((y - v) * f, (u - x) * f);
        self.path(
            c,
            &[
                (x + a, y + b),
                (u + a, v + b),
                (u - a, v - b),
                (x - a, y - b),
            ],
        );
    }
    fn curve(&mut self, c: u32, w: f32, a: Point, b: Point, d: Point) {
        let mut last = a;
        let steps = if (a.0 - d.0).abs() > 80. { 24 } else { 7 };
        for i in 1..=steps {
            let next = quad(a, b, d, i as f32 / steps as f32);
            self.line(c, w, last, next);
            last = next;
        }
    }
}
fn quad(a: Point, b: Point, d: Point, t: f32) -> Point {
    let v = 1. - t;
    (
        a.0 * v * v + 2. * t * v * b.0 + t * t * d.0,
        a.1 * v * v + 2. * t * v * b.1 + t * t * d.1,
    )
}

impl Art {
    pub(super) fn draft(&mut self, style: u32, night: bool) {
        // Keep both lines of text clear, and fade the sky into the editor.
        let zoom = 1.07;
        let base = self.pixels[0];
        Brush::new(self)
            .at(556. - 420. * zoom, 120. - 116. * zoom, zoom, 0.)
            .scene(style, night);
        let fade_height = self.scale * 40.;
        for y in self.top..self.bottom.min(fade_height.ceil() as i32) {
            let t = (y as f32 / fade_height).min(1.);
            let alpha = t * t * (3. - 2. * t);
            let start = (y - self.top) as usize * self.width;
            for pixel in &mut self.pixels[start..start + self.width] {
                *pixel = blend(base, *pixel, alpha);
            }
        }
    }
    pub(super) fn season(&mut self, style: u32, night: bool) {
        let zoom = 120. / 116.;
        Brush::new(self)
            .at(556. - 420. * zoom, 0., zoom, 0.)
            .scene(style, night);
    }
    pub(in crate::view::scenery) fn emblem(
        &mut self,
        style: u32,
        n: bool,
        x: f32,
        y: f32,
        scale: f32,
        angle: f32,
    ) {
        Brush::new(self).at(x, y, scale, angle).mark(style, n);
    }
    pub(super) fn ornament(&mut self, style: u32, n: bool, sidebar: bool) {
        let mut b = Brush::new(self);
        if sidebar {
            b.bouquet(style, n);
        } else {
            for j in 0..3 {
                b.at(
                    19. + 19. * j as f32,
                    if style == settings::MOON { 10. } else { 12. },
                    if j == 1 { 0.55 } else { 0.32 },
                    22. * j as f32,
                )
                .mark(style, n);
            }
        }
    }
}
