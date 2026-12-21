#![allow(dead_code, non_upper_case_globals, non_snake_case)]

use std::{collections::HashSet, f32::consts::PI};

pub mod random;
pub mod lloyd;
pub mod utils;
use crate::{random::XORShift, utils::{axpy, scal}};

// Implementation of : https://arxiv.org/pdf/2611.09501

// Consants for the decay rate law, see page 5 and 6 of paper
const ac: f32 = 0.824;
const ak: f32 = -0.46;
const aB: f32 = 0.9;
const an: f32 = -0.45;
const aT: f32 = -0.11;

const bc: f32 = 0.035;
const bk: f32 = 0.13;
const bn: f32 = 0.88;
const bT: f32 = 0.81;


#[derive(Debug)]
pub struct EMeans {
    T: usize, // Number of epochs
    n: usize, // Number of points in the dataset
    B: usize, // Batch size
    k: usize, // Number of centroids
    dim: usize,
    counts: Vec<f32>, // Counts per centroid
    sums: Vec<Vec<f32>>, // Sums per centroid
    a0: f32, // initial step size
}

/// Calculates the square euclidean distance between a point and a cluster.
/// Time complexity : dim, does not alloc on heap
fn cluster_distance_squared(x: &Vec<f32>, cluster_sum: &Vec<f32>, cluster_num: f32) -> f32 {
    assert!(x.len() == cluster_sum.len()); // Everything had better be of equal dimension
    let mut sum: f32 = 0.0;
    for i in 0..x.len() {
        sum += (x[i] - cluster_sum[i] / cluster_num).powf(2.0);
    }
    return sum;
}

impl EMeans {
    pub fn new(n: usize, k: usize, T: usize, dim: usize) -> Self {
        let B = (bc * (k as f32).powf(bk) * (n as f32).powf(bn) * (T as f32).powf(bT)).floor() as usize;
        let a0 = (ac * (k as f32).powf(ak) * (B as f32).powf(aB) * (n as f32).powf(an) * (T as f32).powf(aT)).min(1.0);
        let emeans = EMeans { T, n, B, k, dim, counts: Vec::with_capacity(k), sums: Vec::with_capacity(k), a0 };
        println!("Chosen parameters {:?}", emeans);
        return emeans;
    }

    /// Returns the index of the cluster closest to the given point.
    /// Time complexity : k * dim
    fn assignment(self: &Self, point: &Vec<f32>) -> usize {
        let mut closest_cluster: usize = 0;
        let mut closest_distance: f32 = f32::INFINITY;
        let mut current_distance: f32;
        for i in 0..(self.k) {
            current_distance = cluster_distance_squared(&point, &self.sums[i], self.counts[i]);
            if current_distance < closest_distance {
                closest_distance = current_distance;
                closest_cluster = i;
            }
        }
        return closest_cluster;
    }

    fn cosine_schedule(self: &Self, t: usize) -> f32 {
        let M = (self.T * (self.n / self.B)) as f32;
        return self.a0 * (0.1 + (1.0 - 0.1) * (0.5) * (1.0 + f32::cos(PI * (t as f32) / M)))
    }

    /// Time should scale as T * floor(n / B) * B * k * dim
    pub fn run(self: &mut Self, points: &Vec<Vec<f32>>) -> Vec<Vec<f32>> {
        let n = points.len();
        let mut prng = XORShift {state: 327423984};
        self.counts = (0..self.k).map(|_| 1e-10).collect();
        self.sums = vec![vec![0.0; self.dim]; self.k];
        for i in 0..self.k  {
            axpy(1e-10, &points[prng.next() % self.n], &mut self.sums[i]);
        }
        let mut t = 0;
        let mut sums: Vec<Vec<f32>> = vec![vec![0.0; self.dim]; self.k];
        println!("Initial loss : {}", self.loss(points));
        let mut points_considered: usize = 0;
        for _ in 0..self.T {
            let mut index_set: HashSet<usize> = HashSet::with_capacity(self.B);
            for _ in 0..(self.n / self.B) {
                index_set.clear();
                prng.set_index_permutation(n, self.B, &mut index_set);
                sums.iter_mut().for_each(|x| x.fill(0.0));

                t += 1;
                let gamma = 1.0 - self.cosine_schedule(t);
                // println!("{}", gamma);
                for cluster_idx in 0..self.k {
                    self.counts[cluster_idx] = gamma * self.counts[cluster_idx];
                    scal(gamma, &mut self.sums[cluster_idx]);
                }
                // This loop should dominate, with a scaling of
                // B * time(assigment) = B * k * dim
                for points_idx in index_set.iter() {
                    let cluster_idx = self.assignment(&points[*points_idx]);
                    self.counts[cluster_idx] += 1.0 - gamma;
                    axpy(1.0 - gamma, &points[*points_idx], &mut self.sums[cluster_idx]);
                }
                points_considered += self.B;
                println!("{}, {}", self.loss(&points), points_considered);
            }
            // println!("{:?}", self.counts);
            // println!("{:?}", self.sums);
        }
        let mut final_counts: Vec<f32> = vec![0.0; n];
        let mut final_clusters: Vec<Vec<f32>> = vec![vec![0.0; self.dim]; n];
        for points_idx in 0..points.len() {
            let cluster_idx = self.assignment(&points[points_idx]);
            final_counts[cluster_idx] += 1.0;
            axpy(1.0, &points[points_idx], &mut final_clusters[cluster_idx]);
        }
        for cluster_idx in 0..self.k {
            scal(1.0 / final_counts[cluster_idx] as f32, &mut final_clusters[cluster_idx]);
        }
        return final_clusters;
    }

    pub fn loss(self: &Self, points: &Vec<Vec<f32>>) -> f32 {
        let mut mse_loss = 0.0;
        for point in points {
            let assignment = self.assignment(point);
            mse_loss += cluster_distance_squared(point, &self.sums[assignment], self.counts[assignment]);
        }
        mse_loss = mse_loss.powf(0.5);
        return mse_loss;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assignment() {
        let cluster1 = vec![1.0, 0.0];
        let cluster2 = vec![0.0, 1.0];
        let cluster3 = vec![-1.0, 0.0];
        let emeans1 = EMeans {
            T: 0,
            n: 1,
            B: 0,
            k: 3,
            dim: 2,
            counts: vec![1.0, 1.0, 1.0],
            sums: vec![cluster1, cluster2, cluster3],
            a0: 0.1,
        };
        let vec = vec![0.0, 0.001];
        assert!(emeans1.assignment(&vec) == 1);
    }

    #[test]
    fn test_usize_division() {
        let a: usize = 3;
        let b: usize = 2;
        assert!(a/b == 1);
        assert!(b/a == 0);
    }

    #[test]
    fn test_rust_ranges() {
        assert!((0..10).collect::<Vec<usize>>().len() == 10);
    }
}
