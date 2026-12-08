use super::{query, studio::Studio};
use crate::{geometry::Point, storage::Store};
use anyhow::Result;
use crossterm::event::{KeyModifiers, MouseButton as B, MouseEvent, MouseEventKind as M};
impl Studio {
    pub fn mouse(&mut self, e: MouseEvent, s: &Store) -> Result<Option<String>> {
        let at = (e.column, e.row).into();
        if e.kind == M::Down(B::Left)
            && let Some((_, cmd)) = self.actions.iter().find(|(r, _)| r.contains(at))
        {
            let cmd = cmd.clone();
            return self.command(s, &cmd).map(Some);
        }
        if !self.canvas.contains(at) || self.tools || self.plates {
            return Ok(None);
        }
        let raw = self.world(e.column, e.row);
        let additive = e.modifiers.contains(KeyModifiers::SHIFT)
            || e.modifiers.contains(KeyModifiers::CONTROL);
        match e.kind {
            M::ScrollUp | M::ScrollDown => {
                self.tab_mut()
                    .camera
                    .zoom(raw, if e.kind == M::ScrollUp { 0.8 } else { 1.25 });
                self.pointer(raw);
            }
            M::Down(B::Middle | B::Right) => self.pan = Some(raw),
            M::Drag(B::Middle | B::Right) => {
                if let Some(anchor) = self.pan {
                    let c = self.tab().camera.center.plus(anchor.minus(raw));
                    if c.valid() {
                        self.tab_mut().camera.center = c
                    }
                }
            }
            M::Up(B::Middle | B::Right) => self.pan = None,
            M::Moved | M::Drag(B::Left) => {
                if self.tool == "select" {
                    self.cursor = Some(raw);
                    self.tag.clear()
                } else {
                    self.pointer(raw)
                }
            }
            M::Down(B::Left) => {
                if self.tool == "select" {
                    self.drag = Some(raw);
                    self.cursor = Some(raw);
                    self.tag.clear()
                } else {
                    self.pointer(raw);
                    return self.place(self.cursor.unwrap_or(raw), s).map(Some);
                }
            }
            M::Up(B::Left) if self.tool == "select" => {
                if let Some(start) = self.drag.take() {
                    let tol = self.tolerance * self.tab().camera.scale;
                    let hits = if start.dist(raw) < self.tab().camera.scale * 0.6 {
                        query::pick(&self.tab().d, raw, tol).into_iter().collect()
                    } else {
                        query::window(&self.tab().d, start, raw)
                    };
                    let t = self.tab_mut();
                    if !additive {
                        t.selected = hits
                    } else {
                        for id in hits {
                            if !t.selected.remove(&id) {
                                t.selected.insert(id);
                            }
                        }
                    }
                    t.measurement = None;
                    self.revision += 1;
                }
            }
            _ => (),
        }
        Ok(None)
    }
    pub fn pan_cells(&mut self, x: f64, y: f64) {
        let v = self.tab().camera;
        let c = v
            .center
            .plus(Point(x * v.scale, y * v.scale * self.aspect()));
        if c.valid() {
            self.tab_mut().camera.center = c
        }
    }
}
