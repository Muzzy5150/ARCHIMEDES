//! Sampled speed controller. Motor motion is integrated exactly for each held torque.
use super::model::{DT, Reading, Readings, Run};
struct Motor {
    target: f64,
    drag: f64,
    inertia: f64,
    kp: f64,
    ki: f64,
    kd: f64,
    limit: f64,
    load: f64,
    decay: f64,
}
#[derive(Default)]
struct State {
    speed: f64,
    angle: f64,
    integral: f64,
    derivative: f64,
    torque: f64,
}
impl Motor {
    fn new(r: &Run) -> Self {
        let p = |k| r.p(k);
        let drag = p("drag");
        let inertia = p("inertia");
        Self {
            target: p("target"),
            drag,
            inertia,
            kp: p("kp"),
            ki: p("ki"),
            kd: p("kd"),
            limit: p("limit"),
            load: p("load"),
            decay: -(-drag * DT / inertia).exp_m1(),
        }
    }
    fn step(&self, s: &mut State) {
        let e = self.target - s.speed;
        let candidate = s.integral + self.ki * e * DT;
        let raw = self.kp * e + candidate - self.kd * s.derivative;
        if raw.abs() <= self.limit || raw.signum() * e <= 0. {
            s.integral = candidate;
        }
        s.torque =
            (self.kp * e + s.integral - self.kd * s.derivative).clamp(-self.limit, self.limit);
        let terminal = (s.torque - self.load) / self.drag;
        let delta = (terminal - s.speed) * self.decay;
        s.angle += terminal * DT + (s.speed - terminal) * (self.inertia / self.drag) * self.decay;
        s.speed += delta;
        // Filter the measured derivative with a fixed 0.1 s first-order time constant.
        s.derivative += (delta / DT - s.derivative) * (1. - (-DT / 0.1).exp());
    }
    fn values(&self, s: &State) -> Readings {
        [
            ("shaft speed", "rad/s", s.speed),
            ("setpoint", "rad/s", self.target),
            ("error", "rad/s", self.target - s.speed),
            ("applied torque", "N m", s.torque),
            ("shaft angle", "rad", s.angle),
        ]
        .map(|(name, unit, value)| Reading { name, unit, value })
        .to_vec()
    }
}
pub fn samples(r: &Run, ticks: &[u32]) -> Vec<Readings> {
    let motor = Motor::new(r);
    let mut s = State::default();
    let mut last = 0;
    ticks
        .iter()
        .map(|&k| {
            for _ in last..k {
                motor.step(&mut s);
            }
            last = k;
            motor.values(&s)
        })
        .collect()
}
