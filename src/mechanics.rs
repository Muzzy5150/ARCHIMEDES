use crate::ui::Ink;
use anyhow::{Result, ensure};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Style,
    symbols::Marker,
    widgets::{
        Paragraph, Wrap,
        canvas::{Canvas, Line},
    },
};
use serde_json::{Value, json};
pub struct Lever {
    arms: [f64; 2],
    forces: [f64; 2],
}
impl Default for Lever {
    fn default() -> Self {
        Self {
            arms: [0.4, 0.8],
            forces: [20., 10.],
        }
    }
}
impl Lever {
    pub fn set(&mut self, arg: &str) -> Result<()> {
        let v = arg
            .split_whitespace()
            .map(str::parse)
            .collect::<std::result::Result<Vec<f64>, _>>()?;
        ensure!(
            v.len() == 4 && v.iter().all(|n| n.is_finite() && *n > 0. && *n <= 1e6),
            "lever LEFT_M RIGHT_M LEFT_N RIGHT_N; positive values up to 1e6"
        );
        self.arms = [v[0], v[1]];
        self.forces = [v[2], v[3]];
        Ok(())
    }
    pub fn torque(&self) -> f64 {
        self.arms[0] * self.forces[0] - self.arms[1] * self.forces[1]
    }
    pub fn record(&self) -> Value {
        json!({"origin":"analytical calculation","model":"ideal static lever v1","arms_m":self.arms,"downward_forces_N":self.forces,"net_torque_Nm":self.torque(),"ideal_left_to_right_advantage":self.arms[0]/self.arms[1]})
    }
    pub fn draw(&self, f: &mut Frame, r: Rect, p: Ink) {
        let [h, g, t] = Layout::vertical([Length(3), Min(3), Length(6)]).areas(r);
        f.render_widget(
            Paragraph::new("MECHANICAL WORKSHOP   /   STATICS\nMoments about a fulcrum")
                .style(Style::new().fg(p.accent)),
            h,
        );
        let [a, b] = self.arms;
        let span = (a + b) * 0.1;
        f.render_widget(
            Canvas::default()
                .background_color(p.panel)
                .marker(Marker::Braille)
                .x_bounds([-a - span, b + span])
                .y_bounds([-1., 1.])
                .paint(|c| {
                    for (x1, y1, x2, y2) in [
                        (-a, 0., b, 0.),
                        (-span, -0.25, 0., 0.),
                        (0., 0., span, -0.25),
                        (-span, -0.25, span, -0.25),
                    ] {
                        c.draw(&Line {
                            x1,
                            y1,
                            x2,
                            y2,
                            color: p.text,
                        });
                    }
                    for (x, force) in [(-a, self.forces[0]), (b, self.forces[1])] {
                        c.draw(&Line {
                            x1: x,
                            y1: 0.85 * force / self.forces[0].max(self.forces[1]),
                            x2: x,
                            y2: 0.,
                            color: p.blue,
                        });
                        c.print(x, 0.05, "▼");
                    }
                }),
            g,
        );
        f.render_widget(Paragraph::new(format!("Left   {a:.3} m × {:.3} N    Right   {b:.3} m × {:.3} N\nNet moment   {:+.4} N·m (counterclockwise positive)\n\n:lever 0.4 0.8 20 10    :capture Balance | #statics",self.forces[0],self.forces[1],self.torque())).style(Style::new().fg(p.text)).wrap(Wrap{trim:true}),t)
    }
}
