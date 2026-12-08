// Unit circle: half the perimeter of each regular polygon bounds pi.
pub fn bounds(sides: u32) -> (f64, f64) {
    let n = f64::from(sides);
    let a = std::f64::consts::PI / n;
    (n * a.sin(), n * a.tan())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_bounds() {
        let (mut lo, mut hi) = (0., 4.);
        for n in [6, 12, 24, 48, 96, 192, 384] {
            let (a, b) = bounds(n);
            assert!(lo < a && a < std::f64::consts::PI && std::f64::consts::PI < b && b < hi);
            lo = a;
            hi = b;
        }
        assert!((bounds(6).0 - 3.).abs() < 1e-12);
    }
}
