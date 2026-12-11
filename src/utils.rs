pub fn axpy(a: f32, x: &Vec<f32>, y: &mut Vec<f32>) {
    assert!(x.len() == y.len());
    for i in 0..x.len() {
        y[i] += a * x[i];
    }
}

pub fn scal(a: f32, x: &mut Vec<f32>) {
    for i in 0..x.len() {
        x[i] *= a;
    }
}