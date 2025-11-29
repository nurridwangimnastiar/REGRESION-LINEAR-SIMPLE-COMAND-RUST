// File: prediksi.rs

// Deskripsi:
// Fungsi untuk memprediksi nilai y baru berdasarkan x baru menggunakan persamaan garis linear.

pub fn prediksi(x_baru: f64, slope: f64, intercept: f64) -> f64 {
    slope * x_baru + intercept
}
