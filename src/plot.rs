//! Shared linear axes for sampled measurements and analytical functions.
use crate::ui::Ink;
use ratatui::text::{Line as TextLine, Span};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Style,
    symbols::Marker,
    widgets::{
        Paragraph,
        canvas::{Canvas, Line, Points},
    },
};
use std::fmt::Write;
pub struct Series {
    pub name: String,
    pub data: Vec<(f64, f64)>,
}
pub struct Plot {
    pub x: String,
    pub y: String,
    pub series: Vec<Series>,
    pub scatter: bool,
}
impl Plot {
    pub(crate) fn bounds(&self, range: Option<[f64; 2]>) -> ([f64; 2], [f64; 2]) {
        fn extent(v: impl Iterator<Item = f64>) -> [f64; 2] {
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for x in v {
                lo = lo.min(x);
                hi = hi.max(x);
            }
            if !lo.is_finite() {
                return [-1., 1.];
            }
            if lo == hi {
                let pad = (lo.abs() * 0.05).max(0.1);
                lo -= pad;
                hi += pad;
            }
            [lo, hi]
        }
        let x = range
            .unwrap_or_else(|| extent(self.series.iter().flat_map(|s| s.data.iter().map(|p| p.0))));
        let y = extent(self.series.iter().flat_map(|s| {
            s.data
                .iter()
                .filter(|p| p.0 >= x[0] && p.0 <= x[1])
                .map(|p| p.1)
        }));
        (x, y)
    }
    pub fn draw(&self, f: &mut Frame, r: Rect, p: Ink, range: Option<[f64; 2]>, cursor: usize) {
        let [top, graph, bottom] = Layout::vertical([Length(2), Min(1), Length(2)]).areas(r);
        let (x, y) = self.bounds(range);
        let colors = [p.accent, p.blue, p.muted];
        let names = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| {
                Span::styled(
                    format!("━ {}   ", s.name),
                    Style::new().fg(colors[i % colors.len()]),
                )
            })
            .collect::<Vec<_>>();
        f.render_widget(
            Paragraph::new(vec![
                TextLine::from(names),
                TextLine::from(format!("{}   {:.3} … {:.3}", self.y, y[0], y[1])),
            ])
            .style(Style::new().fg(p.text)),
            top,
        );
        let point = self
            .series
            .first()
            .and_then(|s| s.data.get(cursor.min(s.data.len().saturating_sub(1))));
        f.render_widget(
            Canvas::default()
                .background_color(p.panel)
                .marker(Marker::Braille)
                .x_bounds(x)
                .y_bounds(y)
                .paint(|c| {
                    if y[0] < 0. && y[1] > 0. {
                        c.draw(&Line {
                            x1: x[0],
                            x2: x[1],
                            y1: 0.,
                            y2: 0.,
                            color: p.muted,
                        })
                    }
                    for (i, s) in self.series.iter().enumerate() {
                        let color = colors[i % 3];
                        if self.scatter || s.data.len() == 1 {
                            c.draw(&Points {
                                coords: &s.data,
                                color,
                            })
                        } else {
                            for w in s.data.windows(2) {
                                c.draw(&Line {
                                    x1: w[0].0,
                                    y1: w[0].1,
                                    x2: w[1].0,
                                    y2: w[1].1,
                                    color,
                                })
                            }
                        }
                    }
                    if let Some(&(a, b)) = point {
                        c.draw(&Line {
                            x1: a,
                            x2: a,
                            y1: y[0],
                            y2: y[1],
                            color: p.muted,
                        });
                        c.print(a, b, "+");
                    }
                }),
            graph,
        );
        let read = point.map_or(String::new(), |v| {
            format!("Cursor   {:.4}, {:.4}", v.0, v.1)
        });
        f.render_widget(
            Paragraph::new(format!("{}   {:.3} … {:.3}    {read}", self.x, x[0], x[1]))
                .style(Style::new().fg(p.muted)),
            bottom,
        );
    }
    pub fn svg(&self, range: Option<[f64; 2]>) -> String {
        let (x, y) = self.bounds(range);
        let sx = |v: f64| 75. + (v - x[0]) * 675. / (x[1] - x[0]);
        let sy = |v: f64| 370. - (v - y[0]) * 295. / (y[1] - y[0]);
        let mut out = String::from(
            "<svg xmlns='http://www.w3.org/2000/svg' width='800' height='450' viewBox='0 0 800 450'><rect width='800' height='450' fill='#101210'/><defs><clipPath id='plot'><rect x='75' y='73' width='675' height='300'/></clipPath></defs><path d='M75 72V370H752' fill='none' stroke='#929789'/>",
        );
        let colors = ["#B39A68", "#7295A3", "#94A684"];
        for (i, s) in self.series.iter().enumerate() {
            let col = colors[i % 3];
            let _ = write!(
                out,
                "<text x='{}' y='27' fill='{col}'>{}</text><g clip-path='url(#plot)'>",
                75 + 210 * i,
                s.name
            );
            if self.scatter || s.data.len() == 1 {
                for &(a, b) in &s.data {
                    let _ = write!(
                        out,
                        "<circle cx='{}' cy='{}' r='2' fill='{col}'/>",
                        sx(a),
                        sy(b)
                    );
                }
            } else {
                let pts = s
                    .data
                    .iter()
                    .map(|&(a, b)| format!("{:.3},{:.3}", sx(a), sy(b)))
                    .collect::<Vec<_>>()
                    .join(" ");
                let _ = write!(
                    out,
                    "<polyline points='{pts}' fill='none' stroke='{col}' stroke-width='2'/>"
                );
            }
            out.push_str("</g>");
        }
        let _ = write!(
            out,
            "<g fill='#E7DFC9' font-family='monospace'><text x='75' y='55'>{}   {:.4} … {:.4}</text><text x='75' y='410'>{}   {:.4} … {:.4}</text></g></svg>",
            self.y, y[0], y[1], self.x, x[0], x[1]
        );
        out
    }
}
pub fn pi() -> Plot {
    let series = (0..=1)
        .map(|bound| Series {
            name: ["Inscribed", "Circumscribed"][bound].into(),
            data: (0..7)
                .map(|k| {
                    let n = 6 << k;
                    let (lo, hi) = crate::math::bounds(n);
                    (f64::from(n), [lo, hi][bound])
                })
                .collect(),
        })
        .collect();
    Plot {
        x: "polygon sides".into(),
        y: "perimeter / diameter".into(),
        series,
        scatter: false,
    }
}
