// File: inisialisasi.rs

// Deskripsi:
// Menginisialisasi variabel-variabel yang dibutuhkan untuk perhitungan.

pub struct Data {
    pub jumlah_x: f64,
    pub jumlah_y: f64,
    pub jumlah_xy: f64,
    pub jumlah_x2: f64,
}

impl Data {
    pub fn new() -> Data {
        Data {
            jumlah_x: 0.0,
            jumlah_y: 0.0,
            jumlah_xy: 0.0,
            jumlah_x2: 0.0,
        }
    }
}
