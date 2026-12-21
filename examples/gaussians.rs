/// Lazy reproduction of the gaussian clustering example on the E-Means website
/// https://e-means.github.io/playground.html. I haven't checked the numbers of
/// points per gaussian, the placement of the gaussians or their covariance,
/// just chose points that looked good to me.

use emeans::random::XORShift;
use emeans::lloyd::*;
use emeans::*;

fn main() {
    let mut points: Vec<Vec<f32>> = Vec::with_capacity(100_000);

    let mut prng = XORShift { state: 1 };

    let coords = [(-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
    let points_per_gaussian = [75_000, 20_000, 5_000];

    for (idx, (coord_x, coord_y)) in coords.iter().enumerate() {
        for _ in 0..points_per_gaussian[idx] {
            let mut new_point = [prng.normal(), prng.normal()].to_vec();
            new_point[0] += coord_x;
            new_point[1] += coord_y;
            points.push(new_point);
        }
    }

    let mut lloyd = LLoyd::new(100_000, 500, 5, 2);
    lloyd.run(&points);
    let mut emeans = EMeans::new(100_000, 500, 5, 2);
    emeans.run(&points);
}
