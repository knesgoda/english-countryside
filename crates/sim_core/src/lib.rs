//! Engine-free primitives for the authoritative simulation.
//!
//! Nothing in this crate knows about rendering, scene nodes, animation names or
//! the wall clock. Everything here is deterministic: the same inputs always
//! produce the same bytes.

pub mod codec;
pub mod hash;
pub mod ids;
pub mod rng;
pub mod route;
pub mod time;

pub use codec::{Dec, DecodeError, Enc, Persist};
pub use hash::StateHasher;
pub use rng::SimRng;
pub use route::Route;
pub use time::{Tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};

/// Position in millimetres on the ground plane, plus elevation. Integer only so
/// that routing costs and travel times never depend on float rounding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PosMm {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl PosMm {
    pub const fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }

    /// Integer Euclidean distance in millimetres (floor of the true distance).
    pub fn dist_mm(self, o: PosMm) -> i64 {
        let dx = (self.x - o.x) as i128;
        let dy = (self.y - o.y) as i128;
        let dz = (self.z - o.z) as i128;
        isqrt((dx * dx + dy * dy + dz * dz) as u128) as i64
    }

    /// Linear interpolation using a rational fraction num/den (integer only).
    pub fn lerp(self, o: PosMm, num: i64, den: i64) -> PosMm {
        if den == 0 {
            return self;
        }
        PosMm {
            x: self.x + (o.x - self.x) * num / den,
            y: self.y + (o.y - self.y) * num / den,
            z: self.z + (o.z - self.z) * num / den,
        }
    }
}

impl Persist for PosMm {
    fn save(&self, e: &mut Enc) {
        e.i64(self.x);
        e.i64(self.y);
        e.i64(self.z);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(PosMm {
            x: d.i64()?,
            y: d.i64()?,
            z: d.i64()?,
        })
    }
}

/// Integer square root (floor).
pub fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x = (n as f64).sqrt() as u128;
    while x * x > n {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isqrt_exact() {
        for n in 0u128..5000 {
            let r = isqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n);
        }
        assert_eq!(PosMm::new(0, 0, 0).dist_mm(PosMm::new(3000, 4000, 0)), 5000);
    }
}
