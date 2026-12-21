use crate::random::XORShift;
use crate::utils::*;

pub struct LLoyd {
    T: usize, // Number of epochs
    n: usize, // Number of points in the dataset
    k: usize, // Number of centroids
    dim: usize,
    centroids: Vec<Vec<f32>>, // Sums per centroid
}

pub fn cluster_distance_squared(x: &Vec<f32>, centroid: &Vec<f32>) -> f32 {
    assert!(x.len() == centroid.len());
    let mut sum: f32 = 0.0;
    for i in 0..x.len() {
        sum += (x[i] - centroid[i]).powf(2.0);
    }
    return sum;
}

impl LLoyd {
    pub fn new(n: usize, k: usize, T: usize, dim: usize) -> Self {
        return LLoyd { T, n, k, dim, centroids: Vec::with_capacity(k) }
    }

    fn assignment(self: &Self, point: &Vec<f32>) -> usize {
        let mut closest_cluster: usize = 0;
        let mut closest_distance: f32 = f32::INFINITY;
        let mut current_distance: f32;
        for i in 0..(self.k) {
            current_distance = cluster_distance_squared(&point, &self.centroids[i]);
            if current_distance < closest_distance {
                closest_distance = current_distance;
                closest_cluster = i;
            }
        }
        return closest_cluster;
    }

    /// Time should scale as T * n * k * dim
    pub fn run(self: &mut Self, points: &Vec<Vec<f32>>) -> Vec<Vec<f32>> {
        let n = points.len();
        let mut prng = XORShift {state: 327423984};
        self.centroids = (0..self.k).map(|_| points[prng.next() % self.n].clone()).collect();
        println!("Initial loss : {}", self.loss(points));
        // println!("{:?}", self.centroids);
        let mut sums: Vec<Vec<f32>> = vec![vec![0.0; self.dim]; self.k];
        let mut counts: Vec<u32> = vec![0; self.k];
        let mut points_considered: usize = 0;
        for _ in 0..self.T {
            sums.iter_mut().for_each(|x| x.fill(0.0));
            counts.fill(0);
            for points_idx in 0..points.len() {
                let centroid_idx = self.assignment(&points[points_idx]);
                counts[centroid_idx] += 1;
                axpy(1.0, &points[points_idx], &mut sums[centroid_idx]);
            }
            // println!("{:?}, {:?}", sums, counts);
            for centroid_idx in 0..self.k {
                self.centroids[centroid_idx] = sums[centroid_idx].clone();
                scal(1.0 / counts[centroid_idx] as f32, &mut self.centroids[centroid_idx]);
            }
            points_considered += n;
            println!("{}, {}", self.loss(&points), points_considered);
        }
        let mut final_counts: Vec<f32> = vec![0.0; n];
        let mut final_centroids: Vec<Vec<f32>> = vec![vec![0.0; self.dim]; n];
        for points_idx in 0..points.len() {
            let cluster_idx = self.assignment(&points[points_idx]);
            final_counts[cluster_idx] += 1.0;
            axpy(1.0, &points[points_idx], &mut final_centroids[cluster_idx]);
        }
        for cluster_idx in 0..self.k {
            scal(1.0 / final_counts[cluster_idx] as f32, &mut final_centroids[cluster_idx]);

        }
        return final_centroids;
    }

    pub fn loss(self: &Self, points: &Vec<Vec<f32>>) -> f32 {
        let mut mse_loss = 0.0;
        for point in points {
            let assignment = self.assignment(point);
            mse_loss += cluster_distance_squared(point, &self.centroids[assignment]);
        }
        mse_loss = mse_loss.powf(0.5);
        return mse_loss;
    }
}
