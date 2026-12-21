/// Here I implement a pseudorandom generator because I said I wasn't going to use
/// any external library and rust does not have a built-in random number generator.

use std::{collections::HashSet, f64};

/// source : https://en.wikipedia.org/wiki/Xorshift
/// I blindly copied it.
pub struct XORShift {
    pub state: usize,
}

impl XORShift {
    pub fn next(self: &mut Self) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        return self.state;
    }

    /// This probably does not behave well when the subset size gets close to the superset size, probably should use
    /// something like partial-fisher-yates too but this is simpler.
    pub fn set_index_permutation(self: &mut Self, collection_len: usize, subset_len: usize, subset: &mut HashSet<usize>) {
        assert!(subset.len() == 0); // subset should be cleared before passing to this function
        assert!(collection_len >= subset_len);
        while subset.len() < subset_len {
            let val = self.next() % collection_len;
            if subset.contains(&val) {
                continue;
            } else {
                subset.insert(val);
            }
        }
    }

    /// Returns uniformly distributed float in [0,1]
    /// (Pseudo-randomly distributed floats between [0, 1] spaced 1/usize::MAX appart to be precise)
    pub fn uniform(self: &mut Self) -> f32 {
        return (self.next() as f32) / (usize::MAX as f32);
    }

    /// Returns uniformly distributed vector
    /// (Pseudo-randomly distributed floats between [0, 1] spaced 1/usize::MAX appart to be precise)
    pub fn uniform_nd(self: &mut Self, dim: usize) -> Vec<f32> {
        let mut point: Vec<f32> = Vec::with_capacity(dim);
        for _ in 0..dim {
            point.push(self.uniform());
        }
        return point;
    }

    /// Normal variable sampling using Box-Muller transform
    /// https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform
    pub fn normal(self: &mut Self) -> f32 {
        let u1 = self.uniform() as f64;
        let u2 = self.uniform() as f64;
        let (sin, cos) = (2.0 * f64::consts::PI * u2).sin_cos();
        let z0 = (-2.0 * u1.ln()).powf(0.5) * sin;
        let z1 = (-2.0 * u1.ln()).powf(0.5) * cos;
        return ((z0 + z1) / 2.0) as f32;
        // Returning either of z0 or z1 also works, this is just more fun.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Run : cargo test -- --no-capture to see the prints.
    // Looks pretty random to me.
    #[test]
    fn test_assignment() {
        let mut prng = XORShift { state: 1 };
        for _ in 0..10 {
            println!("{}", XORShift::next(&mut prng))
        }
        for _ in 0..20 {
            println!("{}", XORShift::next(&mut prng) % 1000)
        }
    }

    #[test]
    fn randomness_test() {
        let mut counts: [usize; 10] = [0; 10];
        let mut prng = XORShift { state: 1 };
        for _ in 0..1_000 {
            counts[XORShift::next(&mut prng) % 10] += 1;
        }
        for i in 0..10 {
            println!("i: {}", (counts[i] as f64) / 1e3);
        }
    }

    #[test]
    fn subset() {
        let mut prng = XORShift { state: 1 };
        let mut set = HashSet::new();
        prng.set_index_permutation(1_000, 100, &mut set);
        assert!(set.len() == 100);
        for element in set.iter() {
            assert!(*element < 1_000)
        }
        set.clear();
        prng.set_index_permutation(1_000_000_000, 1_000_000, &mut set);
        assert!(set.len() == 1_000_000);
        for element in set {
            assert!(element < 1_000_000_000)
        }
    }

    #[test]
    fn test_uniform() {
        let mut prng = XORShift { state: usize::MAX / 2 };
        for _ in 0..10 {
            println!("{}", XORShift::uniform(&mut prng))
        }
        let state_saved = prng.state;
        let mut mean = 0.0;
        let sample_size = 1_000_000;
        for _ in 0..sample_size {
            mean += prng.uniform();
        }
        mean /= sample_size as f32;
        let mut variance = 0.0;
        prng.state = state_saved;
        for _ in 0..sample_size {
            variance += (prng.uniform() - mean).powf(2.0);
        }
        variance /= sample_size as f32;
        println!("Mean : {}", mean); // Should be 1/2
        println!("Variance : {}", variance ); // Should be 1/12 = 0.0833...
    }
}
