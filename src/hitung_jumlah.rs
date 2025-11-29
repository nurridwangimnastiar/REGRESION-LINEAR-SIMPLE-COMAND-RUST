// File: hitung_jumlah.rs

// Deskripsi:
// Menghitung jumlah nilai x, y, xy, dan x^2 dari data yang diberikan.

use crate::inisialisasi::Data; // Import struct Data dari modul inisialisasi

pub fn hitung_jumlah(x: &Vec<f64>, y: &Vec<f64>, data: &mut Data) {
    let n = x.len();

    for i in 0..n {
        data.jumlah_x += x[i];
        data.jumlah_y += y[i];
        data.jumlah_xy += x[i] * y[i];
        data.jumlah_x2 += x[i] * x[i];
    }
}
