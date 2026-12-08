use super::{
    math::{Camera, V},
    mesh::{BLUE, BRASS, OLIVE, Scene},
};
use anyhow::{Result, ensure};
use font8x8::UnicodeFonts;
use image::{Rgb, RgbImage};
use serde::{Deserialize, Serialize};
const NEAR: f64 = 0.12;
pub const MODES: [Mode; 6] = [
    Mode::Technical,
    Mode::Shaded,
    Mode::Wire,
    Mode::Hidden,
    Mode::Blueprint,
    Mode::Normals,
];
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Mode {
    Technical,
    Shaded,
    Wire,
    Hidden,
    Blueprint,
    Normals,
}
pub struct View {
    pub camera: Camera,
    pub center: V,
    pub radius: f64,
    pub width: u32,
    pub height: u32,
}
impl View {
    pub(super) fn eye(&self, p: V) -> V {
        let p = self
            .camera
            .rotation
            .rotate((p - self.center) * (1. / self.radius));
        V(p.0, p.1, 3. - p.2)
    }
    pub(super) fn project_segment(&self, mut a: V, mut b: V) -> Option<[V; 2]> {
        if a.2 < NEAR && b.2 < NEAR {
            return None;
        }
        if a.2 < NEAR {
            a = intersect(a, b);
        } else if b.2 < NEAR {
            b = intersect(a, b);
        }
        Some([self.project(a), self.project(b)])
    }
    fn scale(&self) -> f64 {
        self.width.min(self.height) as f64 * 0.45 * self.camera.zoom
    }
    pub(super) fn project(&self, p: V) -> V {
        let k = if self.camera.perspective {
            3. / p.2
        } else {
            1.
        };
        V(
            self.width as f64 * (0.5 + self.camera.pan[0]) + self.scale() * k * p.0,
            self.height as f64 * (0.5 + self.camera.pan[1]) - self.scale() * k * p.1,
            if self.camera.perspective {
                1. / p.2
            } else {
                -p.2
            },
        )
    }
    pub fn unproject(&self, x: f64, y: f64, z: f64) -> V {
        let d = if self.camera.perspective { 1. / z } else { -z };
        let k = self.scale() * if self.camera.perspective { 3. / d } else { 1. };
        let v = V(
            (x - self.width as f64 * (0.5 + self.camera.pan[0])) / k,
            (self.height as f64 * (0.5 + self.camera.pan[1]) - y) / k,
            3. - d,
        );
        let q = self.camera.rotation;
        self.center + super::math::Q(q.0, -q.1).rotate(v) * self.radius
    }
}
fn intersect(a: V, b: V) -> V {
    a + (b - a) * ((NEAR - a.2) / (b.2 - a.2))
}
fn clip(poly: [V; 3]) -> ([V; 4], usize) {
    let mut out = [V::default(); 4];
    let mut n = 0;
    let mut prev = poly[2];
    for p in poly {
        if (p.2 >= NEAR) != (prev.2 >= NEAR) {
            out[n] = intersect(prev, p);
            n += 1;
        }
        if p.2 >= NEAR {
            out[n] = p;
            n += 1;
        }
        prev = p;
    }
    (out, n)
}
fn edge(a: V, b: V, x: f64, y: f64) -> f64 {
    (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)
}
#[derive(Default)]
pub struct Framebuffer {
    pub image: RgbImage,
    depth: Vec<f32>,
    ids: Vec<u16>,
    budget: u64,
    pub view: Option<View>,
}
impl Framebuffer {
    pub fn pick(&self, x: u32, y: u32) -> Option<(usize, V)> {
        let v = self.view.as_ref()?;
        if x >= v.width || y >= v.height {
            return None;
        }
        let i = (y * v.width + x) as usize;
        let id = *self.ids.get(i)?;
        if id == 0 {
            return None;
        }
        Some((
            id as usize - 1,
            v.unproject(x as f64 + 0.5, y as f64 + 0.5, self.depth[i] as f64),
        ))
    }
    fn triangle(&mut self, tri: [V; 3], color: [u8; 3], id: u16) -> Result<()> {
        let [a, b, c] = tri;
        let area = edge(a, b, c.0, c.1);
        if area.abs() < 1e-10 {
            return Ok(());
        }
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        let x0 = lo.0.floor().max(0.) as u32;
        let y0 = lo.1.floor().max(0.) as u32;
        let x1 = (hi.0.ceil() as u32).min(self.image.width());
        let y1 = (hi.1.ceil() as u32).min(self.image.height());
        let cost = u64::from(x1.saturating_sub(x0)) * u64::from(y1.saturating_sub(y0));
        ensure!(
            cost <= self.budget,
            "Raster work limit reached. Reduce zoom or mesh complexity."
        );
        self.budget -= cost;
        for y in y0..y1 {
            let py = y as f64 + 0.5;
            for x in x0..x1 {
                let px = x as f64 + 0.5;
                let u = edge(b, c, px, py) / area;
                let v = edge(c, a, px, py) / area;
                let w = 1. - u - v;
                if u.min(v).min(w) < -1e-10 {
                    continue;
                }
                let z = (u * a.2 + v * b.2 + w * c.2) as f32;
                let idx = (y * self.image.width() + x) as usize;
                if z > self.depth[idx] {
                    self.depth[idx] = z;
                    self.ids[idx] = id;
                    self.image.put_pixel(x, y, Rgb(color));
                }
            }
        }
        Ok(())
    }
    fn line(&mut self, a: V, b: V, color: [u8; 3], id: u16, depth: bool) {
        let d = b - a;
        let (mut lo, mut hi) = (0_f64, 1_f64);
        for (start, delta, max) in [
            (a.0, d.0, self.image.width() as f64 - 1.),
            (a.1, d.1, self.image.height() as f64 - 1.),
        ] {
            if delta.abs() < 1e-14 {
                if start < 0. || start > max {
                    return;
                }
            } else {
                let t0 = -start / delta;
                let t1 = (max - start) / delta;
                lo = lo.max(t0.min(t1));
                hi = hi.min(t0.max(t1));
            }
        }
        if lo > hi {
            return;
        }
        let p = a + d * lo;
        let delta = d * (hi - lo);
        let steps = delta.0.abs().max(delta.1.abs()).ceil().max(1.) as usize;
        for i in 0..=steps {
            let v = p + delta * (i as f64 / steps as f64);
            let x = (v.0.round() as u32).min(self.image.width() - 1);
            let y = (v.1.round() as u32).min(self.image.height() - 1);
            let k = (y * self.image.width() + x) as usize;
            if !depth || v.2 as f32 + 0.002 >= self.depth[k] {
                self.image.put_pixel(x, y, Rgb(color));
                if id != 0 {
                    self.ids[k] = id;
                    self.depth[k] = self.depth[k].max(v.2 as f32);
                }
            }
        }
    }
    fn segment(&mut self, view: &View, a: V, b: V, color: [u8; 3], id: u16, depth: bool) {
        if let Some([p, q]) = view.project_segment(a, b) {
            self.line(p, q, color, id, depth);
        }
    }
    fn label(&mut self, x: i32, y: i32, ch: char, color: [u8; 3]) {
        if let Some(rows) = font8x8::BASIC_FONTS.get(ch) {
            for (i, row) in rows.iter().enumerate() {
                for j in 0..8 {
                    let (px, py) = (x + j, y + i as i32);
                    if row & (1 << j) != 0
                        && px >= 0
                        && py >= 0
                        && (px as u32) < self.image.width()
                        && (py as u32) < self.image.height()
                    {
                        self.image.put_pixel(px as u32, py as u32, Rgb(color));
                    }
                }
            }
        }
    }
    pub fn render(
        &mut self,
        scene: &Scene,
        view: View,
        mode: Mode,
        grid: bool,
        cull: bool,
    ) -> Result<()> {
        let (w, h) = (view.width, view.height);
        ensure!(
            w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 1_048_576,
            "Invalid render dimensions"
        );
        let bg = if scene.plate.is_some() {
            [9, 15, 21]
        } else if mode == Mode::Blueprint {
            [20, 36, 48]
        } else {
            [22, 26, 24]
        };
        let n = (w * h) as usize;
        if self.image.dimensions() != (w, h) {
            self.image = RgbImage::new(w, h);
        }
        for c in self.image.pixels_mut() {
            *c = Rgb(bg);
        }
        self.depth.resize(n, 0.);
        self.depth.fill(f32::NEG_INFINITY);
        self.ids.resize(n, 0);
        self.ids.fill(0);
        self.budget = 42_000_000;
        if grid {
            for i in -8..=8 {
                let k = i as f64 / 6.;
                let color = if i == 0 { [74, 87, 77] } else { [43, 51, 46] };
                for (a, b) in [
                    (V(k, -1.34, -0.73), V(k, 1.34, -0.73)),
                    (V(-1.34, k, -0.73), V(1.34, k, -0.73)),
                ] {
                    self.segment(
                        &view,
                        view.eye(view.center + a * view.radius),
                        view.eye(view.center + b * view.radius),
                        color,
                        0,
                        false,
                    );
                }
            }
        }
        let light = V(-0.37, 0.62, 0.76).unit();
        let mut edges = Vec::new();
        for (oi, (obj, m)) in scene.objects.iter().zip(scene.transforms()).enumerate() {
            let eye: Vec<V> = obj
                .mesh
                .vertices
                .iter()
                .map(|p| view.eye(m.point(*p)))
                .collect();
            let id = (oi + 1) as u16;
            let palette = scene.plate.as_ref().and_then(|p| p.face_colors.get(&oi));
            for (fi, face) in obj.mesh.faces.iter().enumerate() {
                let [a, b, c] = face.map(|i| eye[i]);
                let raw = (b - a).cross(c - a);
                let mut normal = V(-raw.0, -raw.1, raw.2).unit();
                let facing = if view.camera.perspective {
                    normal.dot(V(-a.0, -a.1, a.2))
                } else {
                    normal.2
                };
                if cull && !obj.double_sided && facing <= 0. && mode != Mode::Wire {
                    continue;
                }
                if facing < 0. {
                    normal = -normal;
                }
                let intensity = 0.37 + 0.63 * normal.dot(light).max(0.);
                let color = match mode {
                    Mode::Normals => {
                        [normal.0, normal.1, normal.2].map(|v| ((0.5 + v * 0.5) * 255.) as u8)
                    }
                    Mode::Shaded if palette.is_some() => palette.unwrap()[fi],
                    Mode::Hidden => bg,
                    Mode::Blueprint => [34, 55, 68],
                    _ => obj.color.map(|x| (x as f64 * intensity).min(255.) as u8),
                };
                if mode != Mode::Wire {
                    let (v, n) = clip([a, b, c]);
                    for j in 2..n {
                        self.triangle(
                            [
                                view.project(v[0]),
                                view.project(v[j - 1]),
                                view.project(v[j]),
                            ],
                            color,
                            id,
                        )?;
                    }
                }
                if obj.mesh.lines.is_empty()
                    && matches!(mode, Mode::Wire | Mode::Hidden | Mode::Blueprint)
                {
                    for (p, q) in [(a, b), (b, c), (c, a)] {
                        edges.push((p, q, id, obj.color));
                    }
                }
            }
            if !obj.mesh.lines.is_empty()
                && (obj.mesh.faces.is_empty() || mode != Mode::Shaded && mode != Mode::Normals)
            {
                for &[a, b] in &obj.mesh.lines {
                    edges.push((eye[a], eye[b], id, obj.color));
                }
            }
        }
        for (a, b, id, mat) in edges {
            let col = match mode {
                Mode::Blueprint => [161, 192, 207],
                Mode::Technical => mat.map(|c| (f64::from(c) * 0.81) as u8),
                _ => mat,
            };
            self.segment(&view, a, b, col, id, mode != Mode::Wire);
        }
        if let Some(plate) = &scene.plate {
            if mode == Mode::Shaded
                && let Some(g) = &plate.globe
            {
                for (idx, (&id, &depth)) in self.ids.iter().zip(&self.depth).enumerate() {
                    if usize::from(id) == g.id + 1 {
                        let x = idx as u32 % w;
                        let y = idx as u32 / w;
                        let world = view.unproject(x as f64 + 0.5, y as f64 + 0.5, depth as f64);
                        self.image.put_pixel(x, y, Rgb(g.color(world)));
                    }
                }
            }
            let mut occupied: Vec<(i32, i32, i32)> = Vec::new();
            for mark in &plate.marks {
                let eye = view.eye(mark.at);
                if eye.2 < NEAR {
                    continue;
                }
                let p = view.project(eye);
                if p.0 < 0. || p.1 < 0. || p.0 >= w as f64 || p.1 >= h as f64 {
                    continue;
                }
                let (x, y) = (p.0 as i32, p.1 as i32);
                let size = (mark.radius * h as f64 / 520.).round().clamp(0., 5.) as i32;
                if mark.radius > 0. {
                    for dy in -size..=size {
                        for dx in -size..=size {
                            let (a, b) = (x + dx, y + dy);
                            if dx * dx + dy * dy <= size * size
                                && a >= 0
                                && b >= 0
                                && a < w as i32
                                && b < h as i32
                            {
                                self.image.put_pixel(a as u32, b as u32, Rgb(mark.color));
                            }
                        }
                    }
                }
                if !mark.label.is_empty() && w >= 240 {
                    let start = x + size + 5;
                    let end = start + 8 * mark.label.len() as i32;
                    if end < w as i32
                        && !occupied
                            .iter()
                            .any(|&(a, b, c)| (b - y).abs() < 10 && a < end && start < c)
                    {
                        for (i, ch) in mark.label.chars().enumerate() {
                            self.label(start + 8 * i as i32, y - 4, ch, mark.color);
                        }
                        occupied.push((start, y, end));
                    }
                }
            }
        } else if w > 145 && h > 115 {
            let p = V(38., h as f64 - 33., 0.);
            for (axis, label, color) in [
                (V(1., 0., 0.), 'X', BRASS),
                (V(0., 1., 0.), 'Y', OLIVE),
                (V(0., 0., 1.), 'Z', BLUE),
            ] {
                let v = view.camera.rotation.rotate(axis);
                let end = p + V(v.0, -v.1, 0.) * 23.;
                self.line(p, end, color, 0, false);
                self.label(end.0 as i32 + 1, end.1 as i32 - 4, label, color);
            }
        }
        self.view = Some(view);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::visual::mesh::{Mesh, Scene};
    fn view(perspective: bool) -> View {
        View {
            camera: Camera {
                rotation: Default::default(),
                perspective,
                ..Default::default()
            },
            radius: 1.,
            center: V::default(),
            width: 100,
            height: 100,
        }
    }
    #[test]
    fn clip_and_projection() {
        let (_, n) = clip([V(0., 0., 0.), V(0., 1., 1.), V(1., 0., 1.)]);
        assert_eq!(n, 4);
        for p in [true, false] {
            let v = view(p);
            let a = V(0.3, 0.5, -0.4);
            let q = v.project(v.eye(a));
            assert!((v.unproject(q.0, q.1, q.2) - a).norm() < 1e-12);
        }
    }
    #[test]
    fn independent_occlusion() {
        let mut scene = Scene::default();
        for z in [0.7, -0.7] {
            scene.add(
                "facet",
                Mesh {
                    vertices: vec![V(-1., -1., z), V(1., -1., z), V(0., 1., z)],
                    faces: vec![[0, 1, 2]],
                    lines: vec![],
                },
                BRASS,
            );
        }
        let mut f = Framebuffer::default();
        for p in [false, true] {
            f.render(&scene, view(p), Mode::Shaded, false, true)
                .unwrap();
            let (id, pos) = f.pick(50, 50).unwrap();
            assert_eq!(id, 0);
            assert!((pos.2 - 0.7).abs() < 1e-6);
        }
    }
}
