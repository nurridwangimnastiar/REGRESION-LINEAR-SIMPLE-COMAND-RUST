// File: hitung_slope_intercept.rs

// Deskripsi:
// Menghitung nilai slope (m) dan intercept (c) menggunakan metode Least Squares.

use crate::inisialisasi::Data; // Import struct Data dari modul inisialisasi

pub fn hitung_slope_intercept(n: f64, data: &Data) -> Result<(f64, f64), String> {
    // 1. Hitung Slope (m)
    let pembilang = (n * data.jumlah_xy - data.jumlah_x * data.jumlah_y);
    let penyebut = (n * data.jumlah_x2 - data.jumlah_x * data.jumlah_x);

    if penyebut == 0.0 {
        return Err("Error: Pembagian oleh nol (Tidak dapat menghitung slope)".to_string());
    }

    let slope = pembilang / penyebut;

    // 2. Hitung Intercept (c)
    let intercept = (data.jumlah_y - slope * data.jumlah_x) / n;

    Ok((slope, intercept))
}
