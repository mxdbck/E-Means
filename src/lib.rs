struct EMeans {
    T: u32, // Number of epochs
    n: u32, // Number of points in the dataset
    B: u32, // Batch size
    k: u32, // Number of centroids
    dim: u32,
    counts: Vec<f32>, // Counts per centroid
    sums: Vec<Vec<f32>>, // Sums per centroid
}

fn cluster_distance_squared(x: &Vec<f32>, cluster_sum: &Vec<f32>, cluster_num: f32) -> f32 {
    assert!(x.len() == cluster_sum.len());
    let mut sum: f32 = 0.0;
    for i in 0..x.len() {
        sum += (x[i] - cluster_sum[i] / cluster_num).powf(2.0);
    }
    return sum;
}

impl EMeans {
    fn assignment(self: Self, point: Vec<f32>) -> u32 {
        let mut closest_cluster: u32 = 0;
        let mut closest_distance: f32 = f32::INFINITY;
        let mut current_distance: f32;
        for i in 0..(self.k as usize) {
            current_distance = cluster_distance_squared(&point, &self.sums[i], self.counts[i]);
            if current_distance < closest_distance {
                closest_distance = current_distance;
                closest_cluster = i as u32;
            }
        }
        return closest_cluster;
    }
}


pub fn add(left: u64, right: u64) -> u64 {
    left + right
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
        };
        assert!(emeans1.assignment(vec![0.0, 0.9]) == 1);
    }
}
