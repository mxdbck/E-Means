// Here I implement a pseudorandom generator because I said I wasn't going to use
// any external library and rust does not have a built-in random number generator.

use std::collections::HashSet;

// source : https://en.wikipedia.org/wiki/Xorshift
// I blindly copied it.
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

    // Worst-case here is quadratic which isn't great, could use partial-fisher-yates too but this is simpler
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
            counts[(XORShift::next(&mut prng) % 10)] += 1;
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
}

