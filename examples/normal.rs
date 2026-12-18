use emeans::random::XORShift;

fn main() {
    let n_bins = 21;
    let range = (-1.75, 1.75);
    let mut prng = XORShift { state: 1 };
    let mut bins: Vec<i32> = vec![0; n_bins];
    let mut max: f32 = 0.0;
    for _ in 0..10_000_000 {
        let mut sample = prng.normal();
        max = max.max(sample.abs());
        sample -= range.0;
        sample /= range.1 - range.0;
        sample *= n_bins as f32;
        if (0.0 <= sample.floor()) && (sample.floor() < n_bins as f32) {
            bins[sample.floor() as usize] += 1;
        }
    }
    for i in 0..n_bins {
        let num_dots = ((bins[i] as f32 * 500.0) / 10_000_000.0).floor() as i32;
        for _ in 0..num_dots {
            print!("•");
        }
        println!();
    }
    println!("{}", max);
}
