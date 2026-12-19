/// Test of clustering performance of points uniformally distributed in equally-spaced squares
/// in the 2D plane.

use emeans::random::XORShift;
use emeans::{lloyd::*, utils::*};
use emeans::*;

fn main() {
    let side_len = 1.0;  // Length of the side of one square
    let rect_dist = 0.5; // Distance from plane origin to square centers;
    let points_per_rect = 100_000;
    let num_points = 4 * points_per_rect;
    let mut points: Vec<Vec<f32>> = Vec::with_capacity(points_per_rect * 4);

    let mut prng = XORShift { state: 1 };

    for coord_x in [-rect_dist, rect_dist] {
        for coord_y in [-rect_dist, rect_dist] {
            for _ in 0..points_per_rect {
                let mut new_point = prng.uniform_nd(2);
                scal(side_len, &mut new_point);
                new_point[0] -= side_len / 2.0;
                new_point[0] += coord_x;
                new_point[1] -= side_len / 2.0;
                new_point[1] += coord_y;
                points.push(new_point);
            }
        }
    }
    println!("{}", num_points);
    println!("{}", points.len());
    let mut lloyd = LLoyd::new(num_points, 4, 10, 2);
    lloyd.run(&points);
    println!("{}", lloyd.loss(&points));
    let mut emeans = EMeans::new(num_points, 4, 10, 2);
    emeans.run(&points);
    println!("{}", emeans.loss(&points));
}
