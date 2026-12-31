# APM Kiosk

Prototype aplikasi native Windows menggunakan Rust dan egui, mengikuti [PRD APM](./PRD_APM.md) dan [Pedoman Desain UI/UX](./docs/UI_UX_DESIGN_RULES.md).

## Status MVP

- Memiliki layar awal dengan 4 card menu terpusat dalam susunan **2 card di atas dan 2 card di bawah**: **1. Daftar Hari Ini** (khusus pasien umum), **2. Check-in Pasien Umum**, **3. Check-in Pasien BPJS**, **4. Cek Nomor Urut Poliklinik**. Area embed Frista mengikuti lebar jendela (jendela dimaksimalkan otomatis bila terlalu sempit). Tema terang dengan palet proposal: Emerald `#0D6E3F`, Digital Teal `#009688`, Tech Navy `#0F2537`, dan putih; tipografi besar, latar lembut, dan status langkah memakai warna brand.
- Setiap alur memiliki **stepper pola Title & Status** (indikator lingkaran bernomor/centang + judul + status Selesai/Berlangsung/Belum mulai, terhubung garis pemisah). Alur check-in BPJS: pengguna memasukkan No. Kartu BPJS/NIK manual (terlihat, minimal 13 digit) → menekan **Lanjutkan** → otomatisasi Frista berjalan di thread latar dengan layar arahan "Tahan posisi wajah Anda di depan kamera sampai kotak biru muncul pada wajah Anda" beserta langkah prosesnya (jendela Frista tertanam di dalam APM dan disembunyikan lagi setelah selesai) → berhasil menampilkan layar **"Selamat! Anda berhasil terdaftar."**
- Belum terhubung ke API SIMRS atau asuransi. Pada Frista 3.0.1 yang sudah login (login manual atau `--frista-login`), nomor diteruskan ke kolom No. BPJS/NIK, tombol "Ambil Foto" ditekan saat wajah terdeteksi dalam kotak biru, lalu tombol "Cari" ditekan sampai pop-up sukses terdeteksi. Nomor antrean/bukti dari SIMRS belum dibuat.
- Tidak mengirim atau menulis identitas ke disk dan tidak membuat nomor antrean; input hanya berada sementara di memori aplikasi dan diteruskan ke kolom Frista pada jalur BPJS.
- Kolom identitas dan nomor antrean menampilkan nilai apa adanya (tidak disamarkan) agar dapat diperiksa; gunakan data uji saja. Jarak antara kolom input dan keypad angka dibuat lebih renggang.
- Gunakan data uji saja. Jangan masukkan data pasien nyata.
- Input menerima scanner USB keyboard-wedge yang mengakhiri hasil scan dengan Enter.
- Tombol navigasi besar dan konsisten: **Kembali ke menu** sebagai aksi sekunder dan aksi utama berpanah sebagai tombol primer; tombol primer aktif setelah input tersedia.
- Footer tetap berada di bawah semua layar dan menampilkan logo YRSI KSWI Jabar — Software House, Tim Pengembangan Teknologi Informasi, hak cipta © 2026, serta keterangan penggunaan internal sesuai proposal.

## Menjalankan

Pastikan Rust stable dan Cargo tersedia, lalu jalankan:

```powershell
cargo run
```

Uji pengisian Frista secara langsung (Frista harus sudah terbuka dan login di layar pengisian No. BPJS):

```powershell
cargo run -- --frista-login
cargo run -- --fill-frista 1234567890123
cargo run -- --fill-frista-capture 1234567890123
cargo run -- --check-frista-button
```

Perintah `--frista-login` membuka Frista bila belum berjalan (path bawaan mesin uji, dapat dioverride dengan env `FRISTA_EXE_PATH`), mengisi username/password dari `.env` (`USERNAME_FRISTA`/`PASSWORD_FRISTA`, file ini sudah masuk `.gitignore`), menekan tombol Login, dan memverifikasi keberhasilan dari munculnya layar No. BPJS. Nilai placeholder `.env` akan ditolak Frista dengan benar. Untuk produksi, kredensial harus dipindah ke Windows Credential Manager sesuai PRD — file `.env` hanya untuk *prototype*/mesin uji terkelola.

Perintah `--fill-frista-capture` menekan tombol "Ambil Foto" sehingga Frista benar-benar mengambil foto wajah dan mengirimkannya untuk pencocokan — hanya gunakan dengan data uji yang diotorisasi pada perangkat uji.

### Label draft otomatis ke printer TM-T82

Setelah verifikasi wajah Frista berhasil (termasuk pop-up verifikasi berulang), APM otomatis mencetak label draft (bukti verifikasi, **bukan** bukti resmi SIMRS) ke printer thermal Epson TM-T82 via spooler Windows (ESC/POS RAW): nama RS dari branding, tanggal/jam WIB, nomor BPJS/NIK, status BERHASIL, dan footer. Kegagalan cetak tidak membatalkan keberhasilan verifikasi — statusnya tampil di layar sukses.

| Kunci | Isi |
|---|---|
| `APM_PRINTER_NAME` | Nama printer tujuan (kosong = cari printer lokal yang namanya mengandung `TM-T82`) |

Uji cetak tanpa alur Frista: `cargo run -- --test-print-label` (mencetak label contoh dengan nomor dummy).

### Kustomisasi branding per rumah sakit (`.env`)

APM dapat dipakai untuk beberapa rumah sakit dengan mengatur kunci berikut di `.env` (variabel environment proses dengan nama sama didahulukan; path relatif terhadap folder tempat `.env` ditemukan; semua opsional — tanpa kunci, branding bawaan RSIA Al-Islam dipakai). Contoh lengkap ada di `.env.example`.

| Kunci | Isi |
|---|---|
| `APM_RS_NAME` | Nama rumah sakit (judul header memakai huruf besar nama ini) |
| `APM_WINDOW_TITLE` | Judul jendela aplikasi; default `{APM_RS_NAME} — Anjungan Pendaftaran Mandiri (APM)` |
| `APM_HEADER_SUBTITLE` | Teks kecil di bawah judul header |
| `APM_FOOTER_TEXT` | Isi footer; gunakan `\n` untuk pindah baris |
| `APM_LOGO_PATH` | Path logo header (PNG/JPG) |
| `APM_WINDOW_ICON_PATH` | Path ikon aplikasi (PNG/JPG/ICO); untuk ikon file `.exe` harus `.ico` dan memerlukan `cargo build` ulang karena dibaca `build.rs` saat kompilasi |
| `APM_JADWAL_API_URL` | URL endpoint API jadwal dokter hari ini (parameter `?hari=RABU` / `&hari=RABU` ditambahkan otomatis sesuai hari terpilih) |
| `APM_JADWAL_BASIC_USER` | Username Basic Auth untuk API jadwal dokter |
| `APM_JADWAL_BASIC_PASS` | Password Basic Auth untuk API jadwal dokter |
| `APM_JADWAL_PHOTO_BASE_URL` | Base URL foto dokter (`baseurl_foto_dokter`) untuk path relatif `url_foto_dokter`; foto JPEG, PNG, dan WebP didukung; kosong = fallback ke origin `APM_JADWAL_API_URL` |

Jalankan pengujian:

```powershell
cargo test
```

## Integrasi berikutnya

Spesifikasi API belum tersedia. Untuk prototype/mesin uji, login Frista 3.0.1 dapat dilakukan lewat `--frista-login` dengan kredensial dari `.env` yang di-*gitignore* (tidak pernah dicetak ke log). Sebelum produksi, kredensial akun layanan wajib dipindah ke Windows Credential Manager/secret store yang disetujui sesuai PRD, dan dukungan otomasi GUI dari vendor tetap perlu dikonfirmasi. Jangan menaruh username/password pada source code atau log.

Pengisian pasca-login diimplementasikan di `src/frista.rs` khusus Frista 3.0.1: kolom No. BPJS adalah jendela `TkChild` tanpa pola UI Automation, jadi otomasi menemukan HWND kolom dan tombol secara spesifik, memverifikasi titik klik berada di atas kontrol tujuan, Frista menjadi jendela aktif, dan fokus keyboard berada pada kolom (Tk menempatkannya di wadah induk kolom) sebelum mengetik. Status tombol "Ambil Foto" tidak terekspos melalui Win32/UIA; tombol dianggap aktif hanya bila teksnya berubah menjadi putih (terdeteksi melalui sampling piksel GDI), lalu klik diverifikasi dengan cara yang sama. Bila verifikasi atau batas tunggu gagal, tidak ada ketikan/klik dan petugas menangani secara manual. Nomor dan data wajah tidak ditulis ke log.
