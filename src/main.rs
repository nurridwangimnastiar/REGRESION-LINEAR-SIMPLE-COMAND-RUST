use std::io;

mod inisialisasi;
mod hitung_jumlah;
mod hitung_slope_intercept;
mod tampilkan_hasil;
mod prediksi;

use inisialisasi::Data;
use hitung_jumlah::hitung_jumlah;
use hitung_slope_intercept::hitung_slope_intercept;
use tampilkan_hasil::tampilkan_hasil;
use prediksi::prediksi;

fn main() {
    // Input Data Pelatihan
    println!("Masukkan jumlah data pelatihan:");
    let mut n_str = String::new();
    io::stdin().read_line(&mut n_str).expect("Gagal membaca baris");
    let n: usize = n_str.trim().parse().expect("Input bukan angka");

    let mut x_data: Vec<f64> = Vec::new();
    let mut y_data: Vec<f64> = Vec::new();

    println!("Masukkan data x dan y (pisahkan dengan spasi):");
    for i in 0..n {
        let mut data_str = String::new();
        io::stdin().read_line(&mut data_str).expect("Gagal membaca baris");
        let data: Vec<f64> = data_str
            .trim()
            .split_whitespace()
            .map(|s| s.parse().expect("Input bukan angka"))
            .collect();

        if data.len() != 2 {
            println!("Error: Masukkan dua angka (x dan y) per baris.");
            return;
        }

        x_data.push(data[0]);
        y_data.push(data[1]);
    }

    let n_f64 = x_data.len() as f64;

    // 1. Inisialisasi Variabel
    let mut data = Data::new();

    // 2. Hitung Jumlah
    hitung_jumlah(&x_data, &y_data, &mut data);

    // 3. Hitung Slope dan Intercept
    match hitung_slope_intercept(n_f64, &data) {
        Ok((slope, intercept)) => {
            // 4. Tampilkan Hasil
            tampilkan_hasil(slope, intercept);

            // 5. Input dan Prediksi Studi Kasus
            loop {
                println!("Masukkan nilai x baru (atau ketik 'selesai' untuk keluar):");
                let mut x_baru_str = String::new();
                io::stdin().read_line(&mut x_baru_str).expect("Gagal membaca baris");
                let x_baru_str = x_baru_str.trim();

                if x_baru_str == "selesai" {
                    break;
                }

                let x_baru: f64 = match x_baru_str.parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!("Input bukan angka yang valid.");
                        continue;
                    }
                };

                let hasil_prediksi = prediksi(x_baru, slope, intercept);
                println!("Prediksi untuk x = {} adalah: {}", x_baru, hasil_prediksi);
            }
        }
        Err(e) => {
            println!("{}", e);
        }
    }
}
