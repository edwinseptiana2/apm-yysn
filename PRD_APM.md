# Product Requirements Document (PRD)

## Anjungan Pendaftaran Mandiri (APM)

| Informasi | Nilai |
|---|---|
| Status | Draft; MVP teknis dimulai |
| Versi | 0.2 |
| Tanggal | 23 Desember 2026 |
| Pemilik produk | Belum ditentukan |
| Produk | APM pendaftaran rawat jalan |
| Arah implementasi | Rust + egui, aplikasi kiosk native Windows (MVP) |

> Dokumen ini merupakan rancangan awal. Kebijakan rumah sakit, alur SIMRS, ketentuan BPJS Kesehatan, dan kontrak integrasi vendor harus divalidasi sebelum desain teknis atau implementasi disetujui.

## 1. Ringkasan

APM adalah layanan mandiri di area pendaftaran rumah sakit untuk membantu pasien rawat jalan melakukan identifikasi, memilih tujuan layanan, menyelesaikan pemeriksaan administrasi sesuai jenis pembiayaan, dan memperoleh bukti pendaftaran serta nomor antrean.

APM mendukung tiga jalur:

1. **Pasien umum** — identifikasi pasien, pemilihan poli/jadwal, konfirmasi biaya atau arahan pembayaran, lalu penerbitan bukti dan antrean.
2. **Pasien asuransi non-BPJS** — identifikasi, pemilihan polis/penjamin, pengecekan kelengkapan atau status penjaminan sesuai kebijakan rumah sakit, lalu bukti dan antrean.
3. **Pasien BPJS/JKN** — identifikasi dan pemeriksaan kepesertaan/rujukan yang diwajibkan, termasuk menjalankan verifikasi melalui sistem BPJS yang terotorisasi, lalu bukti dan antrean.

Pengalaman pasien harus terasa sebagai satu alur. Integrasi pendaftaran dan lookup internal/asuransi/BPJS direncanakan menggunakan API. Stakeholder mengonfirmasi bahwa pencocokan wajah melalui aplikasi Frista memerlukan login GUI dan akun layanan khusus yang telah diotorisasi. Otomasi login Frista harus berjalan hanya pada perangkat Windows terkelola, menggunakan penyimpanan kredensial aman OS/secret store, tidak menyimpan password di source/config/log, serta memverifikasi state aplikasi sebelum meneruskan data pasien. Detail API, executable, form login, dan metode otomasi yang didukung masih perlu dikonfirmasi sebelum adapter produksi dibuat.

## 2. Masalah dan peluang

Pendaftaran manual dapat menimbulkan antrean, pengisian data berulang, kesalahan administrasi, dan ketidakjelasan status pasien sebelum menuju poli. Pasien dengan pembiayaan berbeda juga memerlukan pemeriksaan yang berbeda. APM berpeluang memindahkan langkah administrasi yang aman dan dapat divalidasi ke layanan mandiri, sambil tetap menyediakan bantuan manusia untuk kasus pengecualian.

## 3. Tujuan dan metrik keberhasilan

Target angka berikut adalah **usulan awal**; baseline dan target final perlu disepakati setelah pengukuran proses saat ini.

| Tujuan | Metrik usulan |
|---|---|
| Mengurangi beban pendaftaran rutin | Persentase pendaftaran rawat jalan yang selesai melalui APM |
| Mempercepat proses pasien | Median waktu dari mulai hingga bukti pendaftaran diterbitkan |
| Menjaga ketepatan administrasi | Persentase pendaftaran yang tidak memerlukan koreksi petugas |
| Menyediakan pengalaman yang mudah | Tingkat penyelesaian mandiri dan tingkat pasien yang meminta bantuan |
| Menjaga kontinuitas layanan | Ketersediaan APM selama jam operasional dan persentase transaksi yang berhasil |
| Mengendalikan masalah verifikasi | Tingkat keberhasilan verifikasi BPJS dan proporsi kasus yang dialihkan ke petugas |

Target awal yang dapat diuji dalam pilot: minimal 70% transaksi yang memenuhi syarat selesai mandiri; median penyelesaian di bawah 5 menit untuk pasien dengan data dan dokumen lengkap; dan tidak ada insiden kredensial operator tersimpan/terekspos. Target ini bukan komitmen produksi sampai baseline dan cakupan kasus disepakati.

## 4. Bukan tujuan (out of scope)

- Menggantikan SIMRS, sistem antrean rumah sakit, sistem pembayaran, atau sistem penjamin.
- Mendiagnosis pasien, memberikan triase klinis, atau menentukan urgensi klinis.
- Menjamin persetujuan klaim atau pembayaran oleh asuransi/BPJS.
- Mengotomatiskan aplikasi pihak ketiga melalui simulasi keyboard/mouse atau menyimpan password operator tanpa persetujuan tertulis dan kontrol keamanan yang memadai.
- Mengelola pendaftaran rawat inap atau layanan selain rawat jalan pada rilis pertama.

## 5. Pengguna dan stakeholder

### Pengguna utama

- Pasien dewasa yang mendaftar untuk dirinya sendiri.
- Pendamping/wali yang membantu pasien, termasuk pasien anak dan pasien yang membutuhkan bantuan aksesibilitas.
- Petugas pendaftaran/help desk yang menangani pengecualian dan pasien yang memerlukan bantuan.

### Stakeholder

- Pemilik proses pendaftaran dan manajemen rumah sakit.
- Tim SIMRS/IT dan vendor SIMRS.
- Tim BPJS/administrasi JKN dan pemilik aplikasi verifikasi eksternal.
- Tim kasir/keuangan serta pengelola hubungan dengan asuransi.
- Tim keamanan informasi, privasi, kepatuhan, dan perlindungan data.
- Pengelola fasilitas, jaringan, dan perangkat kiosk.

## 6. Asumsi dan prasyarat

1. Rilis pertama berfokus pada pendaftaran **rawat jalan** di satu rumah sakit/lokasi.
2. Rumah sakit memiliki sumber data pasien, jadwal/poli, serta nomor antrean yang dapat diintegrasikan melalui SIMRS atau layanan perantara yang disetujui.
3. Rumah sakit akan menentukan metode pencarian pasien yang diizinkan, misalnya nomor rekam medis, NIK, tanggal lahir, atau kombinasi atribut. APM harus menghindari menampilkan data pasien yang tidak cocok.
4. Kebijakan rumah sakit menentukan apakah pasien dapat memilih poli/jadwal di APM atau hanya melakukan check-in atas kunjungan yang sudah dibuat.
5. API untuk insert/lookup pasien umum, asuransi, dan BPJS tersedia menurut stakeholder; spesifikasi kontrak, autentikasi, dan lingkungan uji masih perlu disediakan.
6. Untuk Frista versi 3.0.1, penggunaan akun layanan khusus untuk login otomatis telah dinyatakan diotorisasi oleh stakeholder. Binary telah dikonfirmasi oleh pengguna terhadap sumber resmi, tetapi dukungan/kontrak otomasi GUI dan kontrol UI masih perlu dikonfirmasi.
7. Scanner MVP adalah USB keyboard-wedge yang mengirim hasil scan diikuti Enter.
8. Rumah sakit menentukan aturan untuk pasien baru, perubahan jadwal, surat rujukan, surat kontrol, pasien terlambat, dan kondisi yang wajib ditangani petugas.

## 7. Alur utama

### 7.1 Alur umum

1. Layar awal menampilkan empat menu dalam susunan dua card per baris: **Daftar Hari Ini** (pasien umum), **Check-in Pasien Umum**, **Check-in Pasien BPJS**, dan **Cek Nomor Urut Poliklinik**.
2. Pasien memilih salah satu menu dan menyetujui pemberitahuan penggunaan data yang relevan.
3. Pasien memasukkan atau memindai atribut identifikasi yang disetujui.
4. Sistem mencari pasien melalui SIMRS dan meminta konfirmasi identitas dengan informasi minimum yang diperlukan.
5. Pasien memilih kunjungan yang tersedia atau memilih poli/jadwal sesuai kebijakan.
6. APM menjalankan validasi administrasi sesuai jenis pembiayaan.
7. Jika data valid, APM mengonfirmasi ringkasan kunjungan dan meminta persetujuan akhir pasien.
8. APM mengirim pendaftaran/check-in ke SIMRS dan memperoleh nomor antrean atau status transaksi.
9. APM menampilkan hasil dan menerbitkan bukti sesuai pilihan rumah sakit (misalnya cetak atau kode referensi). Bukti hanya memuat informasi minimum yang diperlukan.
10. Sesi diakhiri dan layar dibersihkan dari informasi pasien.

### 7.2 Daftar hari ini dan check-in pasien umum

1. Identifikasi pasien dan kunjungan.
2. Tampilkan poli, jadwal, dan informasi biaya atau instruksi pembayaran sesuai kebijakan.
3. Jika pembayaran harus dilakukan sebelum pendaftaran selesai, arahkan ke kasir/payment channel yang ditentukan dan jangan menandai transaksi lunas tanpa konfirmasi dari sistem pembayaran.
4. Setelah syarat pendaftaran terpenuhi, daftarkan/check-in pasien dan keluarkan antrean.

### 7.3 Jalur asuransi non-BPJS

1. Identifikasi pasien dan kunjungan.
2. Pilih atau konfirmasi perusahaan asuransi dan data polis yang diperlukan.
3. Validasi data penjaminan melalui integrasi yang tersedia atau catat status untuk verifikasi petugas, sesuai kebijakan.
4. Jika status belum tersedia, tidak valid, atau membutuhkan dokumen tambahan, tampilkan instruksi yang jelas dan alihkan pasien ke petugas.
5. Jangan menyatakan klaim dijamin sebelum ada konfirmasi dari sumber yang berwenang.

### 7.4 Jalur BPJS/JKN dan pencocokan wajah Frista

1. Identifikasi pasien dan pastikan kunjungan/poli sesuai aturan rumah sakit.
2. Kumpulkan hanya atribut yang diperlukan untuk pemeriksaan kepesertaan/rujukan.
3. Kirim permintaan pemeriksaan kepesertaan/rujukan melalui API BPJS resmi yang disediakan rumah sakit.
4. Setelah pemberitahuan dan persetujuan yang diwajibkan diberikan, jalankan pencocokan wajah di Frista pada workstation Windows terkelola; autentikasi otomatis menggunakan akun layanan yang diotorisasi dan rahasia dari Windows Credential Manager/secret store. Jika pasien menolak atau tidak dapat menggunakan pencocokan wajah, sediakan jalur bantuan petugas sesuai kebijakan.
5. Setelah state login Frista terverifikasi, kirim NIK atau nomor BPJS pasien sesuai kontrak integrasi. Jangan meneruskan alur sebelum hasil pencocokan yang valid diterima.
6. Jika login, state UI, atau pencocokan gagal, minta bantuan petugas; jangan menganggap verifikasi berhasil atau mengulang permintaan secara membabi buta.
7. Hanya setelah persyaratan BPJS dan pencocokan wajah yang berlaku terpenuhi, kirim pendaftaran/check-in ke SIMRS dan keluarkan nomor antrean.

### 7.5 Cek nomor urut poliklinik

1. Pasien memasukkan atau memindai nomor referensi yang ditentukan rumah sakit.
2. APM mencari status antrean melalui SIMRS dan menampilkan nomor urut/poli yang cocok setelah konfirmasi identitas minimum.
3. Jika lookup SIMRS belum tersedia atau data tidak cocok, APM memberikan arahan bantuan tanpa menampilkan informasi pasien lain.

#### Prinsip integrasi aplikasi eksternal

- Gunakan API resmi untuk insert/lookup pasien umum, asuransi, dan BPJS sesuai kontrak yang disediakan.
- Untuk Frista, otomasi login GUI dengan akun layanan khusus hanya pada workstation Windows terkelola yang diotorisasi. Ambil rahasia dari Windows Credential Manager atau secret store yang disetujui; jangan menanam username/password ke source code, konfigurasi biasa, repositori, atau log.
- Validasi executable Frista terhadap sumber resmi dan tanda tangan vendor atau hash yang telah disetujui sebelum mengambil rahasia akun layanan. Jika integritas/versi executable belum dikonfirmasi, jangan jalankan login otomatis.
- Gunakan otomasi UI yang terikat pada window/control yang tepat dan state yang terverifikasi; jangan mengirim ketikan kredensial secara membabi buta berdasarkan fokus global.
- Batasi akses perangkat dan akun layanan, terapkan hak minimum, rotasi kredensial, audit tanpa mencatat rahasia, dan sediakan fallback petugas.
- Jika aplikasi berubah, kontrol login tidak cocok, atau verifikasi gagal/time-out, hentikan alur dan tampilkan eskalasi; jangan menganggap verifikasi berhasil secara default.

## 8. Kebutuhan fungsional

| ID | Kebutuhan | Prioritas |
|---|---|---|
| FR-01 | APM menyediakan menu Daftar Hari Ini, Check-in Pasien Umum, Check-in Pasien BPJS, dan Cek Nomor Urut Poliklinik dalam susunan dua card per baris. | P0 |
| FR-02 | APM menerima identitas melalui input atau scanner keyboard-wedge, lalu mencari pasien dengan metode yang disetujui dan mengonfirmasi kecocokan sebelum menampilkan kunjungan. | P0 |
| FR-03 | APM terhubung ke SIMRS untuk mengambil data relevan serta membuat check-in/pendaftaran dan menerima hasilnya. | P0 |
| FR-04 | APM mencegah pendaftaran ganda untuk pasien, kunjungan, dan tanggal layanan yang sama sesuai aturan rumah sakit. | P0 |
| FR-05 | Jalur umum menampilkan instruksi biaya/pembayaran dan hanya mengakui pembayaran setelah menerima status resmi. | P0 |
| FR-06 | Jalur asuransi mencatat penjamin yang dipilih, hasil validasi yang tersedia, dan kebutuhan tindak lanjut. | P0 |
| FR-07 | Jalur BPJS berjalan terpisah dari check-in pasien umum, menampilkan hasil verifikasi dari integrasi terotorisasi, dan menyediakan penanganan kegagalan/eskalasi. | P0 |
| FR-08 | Bila verifikasi tidak bisa dilakukan otomatis, APM mempertahankan konteks transaksi agar petugas dapat melanjutkan tanpa pasien mengulang semua langkah. | P0 |
| FR-09 | APM menerbitkan nomor antrean/bukti hanya setelah mendapat konfirmasi sukses dari SIMRS. | P0 |
| FR-10 | APM menyediakan bantuan petugas dan instruksi yang jelas untuk kasus yang tidak memenuhi syarat mandiri. | P0 |
| FR-11 | Sesi berakhir otomatis setelah batas waktu tidak aktif yang ditetapkan; data tidak tertinggal pada layar. | P0 |
| FR-12 | Sistem mencatat audit teknis transaksi tanpa menyimpan kredensial atau data berlebihan. | P0 |
| FR-13 | Petugas berwenang dapat melihat status transaksi yang perlu ditindaklanjuti melalui antarmuka terautentikasi. | P1 |
| FR-14 | Antarmuka mendukung bahasa dan opsi aksesibilitas yang disepakati rumah sakit. | P1 |
| FR-15 | APM menyediakan cara pemulihan setelah gangguan, seperti pencarian berdasarkan kode referensi tanpa membuat transaksi duplikat. | P1 |
| FR-16 | APM memungkinkan pasien memeriksa nomor urut poliklinik melalui lookup SIMRS tanpa memulai check-in baru. | P1 |

## 9. Kebutuhan nonfungsional

### Keamanan dan privasi

- Terapkan kontrol akses berbasis peran untuk petugas dan administrator, autentikasi kuat, serta prinsip hak akses minimum.
- Enkripsi data saat transit dan saat disimpan sesuai standar rumah sakit.
- Minimalkan data yang ditampilkan, dicetak, dikirim ke pihak lain, dan disimpan dalam log.
- Jangan menyimpan kata sandi BPJS/operator di basis data atau file aplikasi APM, kode sumber, konfigurasi biasa, atau log. Rahasia akun layanan Frista hanya boleh disimpan di Windows Credential Manager/secret store yang disetujui pada workstation terkelola.
- Berikan pemberitahuan dan dasar pemrosesan yang sesuai untuk pencocokan wajah/biometrik; batasi pemrosesan pada tujuan verifikasi dan jangan menyimpan template biometrik di APM.
- Audit akses dan perubahan status administratif dengan identitas petugas, waktu, tindakan, dan referensi transaksi; jangan memasukkan kredensial atau data kesehatan yang tidak diperlukan ke log.
- Sesi pasien harus terisolasi, dibersihkan otomatis, dan tidak dapat diakses oleh pengguna kiosk berikutnya.
- Tetapkan retensi, penghapusan, pengelolaan insiden, dan dasar pemrosesan data bersama fungsi privasi/kepatuhan rumah sakit sesuai ketentuan yang berlaku.

### Ketersediaan dan kinerja

- Target ketersediaan awal usulan: 99,5% selama jam operasional, tidak termasuk pemeliharaan yang diumumkan.
- Waktu respons target: 95% interaksi lokal di bawah 2 detik; permintaan SIMRS/verifikasi eksternal menampilkan indikator proses dan batas waktu yang disepakati.
- Jika layanan eksternal gagal, tampilkan status gagal secara eksplisit, sediakan nomor referensi, dan jangan mengeluarkan konfirmasi sukses palsu.
- Pastikan pemulihan transaksi idempoten atau dapat diperiksa agar retry tidak menciptakan pendaftaran/antrean ganda.

### Usabilitas dan perangkat

- Antarmuka menggunakan bahasa sederhana, langkah yang jelas, tombol besar, kontras memadai, dan instruksi yang dapat dipahami pasien.
- Tema visual mengikuti palet identitas proposal YRSI KSWI Jabar: Emerald (`#0D6E3F`), Digital Teal (`#009688`), Tech Navy (`#0F2537`), dan putih (`#FFFFFF`), dengan keterbacaan dan kontras yang memadai.
- Tombol navigasi memiliki hierarki visual yang jelas, ukuran sentuh memadai, dan posisi konsisten; aksi utama dinonaktifkan sampai input wajib tersedia. Setiap layar menyediakan opsi kembali ke menu dan bantuan petugas.
- Atur privasi fisik kiosk: posisi layar, timeout, penghapusan sesi, serta pengamanan printer/scanner jika digunakan.
- Kiosk berjalan dalam mode terkelola (kiosk mode), dengan pembaruan OS/aplikasi dan pembatasan akses administratif.

## 10. Data dan integrasi

### Sistem yang berpotensi terlibat

- **SIMRS**: pasien, kunjungan, poli/jadwal, check-in, status, dan nomor antrean.
- **Sistem penjamin/asuransi**: informasi polis atau status kelayakan jika tersedia.
- **Sistem verifikasi BPJS/JKN**: status kepesertaan/rujukan sesuai akses resmi dan aturan yang berlaku.
- **Sistem pembayaran**: status pembayaran bila diperlukan untuk alur pasien umum.
- **Perangkat kiosk**: layar sentuh, scanner, printer, atau pembaca dokumen sesuai kebutuhan lokasi.

### Prinsip integrasi

- Tetapkan kontrak API, pemilik data, otorisasi, timeout, retry, idempotency, dan pemetaan kode status sebelum implementasi.
- Gunakan adapter/integration service untuk membatasi ketergantungan UI kiosk terhadap sistem eksternal.
- Jangan menganggap data pasien yang dimasukkan pengguna sebagai kebenaran final; validasi terhadap sistem sumber.
- Semua integrasi harus memiliki lingkungan uji, akun/identitas uji, serta persetujuan pemilik sistem.

## 11. Pengecualian dan penanganan kesalahan

| Kondisi | Perilaku yang diharapkan |
|---|---|
| Pasien tidak ditemukan atau identitas tidak cocok | Jangan tampilkan rekam pasien yang mirip; arahkan ke petugas. |
| Pasien baru | Berikan jalur pendaftaran pasien baru hanya jika disetujui; jika tidak, arahkan ke petugas. |
| Jadwal/poli tidak tersedia | Tampilkan pilihan yang valid atau instruksi petugas; jangan membuat kunjungan tanpa konfirmasi. |
| Verifikasi penjamin gagal/tidak tersedia | Pertahankan konteks transaksi, tampilkan status pending/gagal yang benar, dan arahkan ke petugas. |
| SIMRS tidak merespons | Jangan menerbitkan bukti sukses; sediakan kode referensi dan prosedur pemulihan. |
| Pembayaran belum terkonfirmasi | Jangan tandai lunas atau menyelesaikan check-in yang mensyaratkan pembayaran. |
| Pasien membatalkan atau sesi timeout | Hentikan alur, batalkan operasi yang belum dikomit jika memungkinkan, dan bersihkan layar. |
| Gangguan perangkat cetak | Tetap tampilkan status/nomor referensi di layar dan berikan jalur bantuan; jangan mengulang pendaftaran. |

## 12. Kriteria penerimaan

Rilis pilot dapat diterima bila:

1. Pasien yang memenuhi syarat dapat menyelesaikan alur umum, asuransi, dan BPJS sesuai kebijakan lokasi uji.
2. Pendaftaran dan nomor antrean hanya dikonfirmasi setelah SIMRS menyatakan transaksi berhasil.
3. Kegagalan atau timeout pada verifikasi BPJS tidak pernah diperlakukan sebagai keberhasilan dan dapat dilanjutkan oleh petugas.
4. Tidak terjadi pembuatan check-in ganda ketika permintaan diulang atau koneksi pulih.
5. Informasi satu pasien tidak terlihat pada sesi kiosk berikutnya; timeout dan penghapusan sesi teruji.
6. Tidak ada password operator tersimpan pada kiosk, aplikasi APM, source/configuration biasa, atau log.
7. Petugas berwenang dapat menemukan dan melanjutkan transaksi yang dieskalasikan menggunakan kode referensi.
8. Pengujian keamanan, privasi, aksesibilitas dasar, pemulihan gangguan, dan UAT dengan petugas/pasien perwakilan telah disetujui.
9. Ada SOP operasional, dukungan, eskalasi, dan prosedur manual saat APM/SIMRS/integrasi tidak tersedia.

## 13. Rencana rilis

### Fase 0 — Discovery dan validasi

- Petakan proses pendaftaran saat ini per jenis pembiayaan.
- Konfirmasi cakupan pasien, jam operasional, aturan check-in, dan kasus pengecualian.
- Inventarisasi SIMRS, aplikasi BPJS eksternal, sistem asuransi, dan pembayaran.
- Minta spesifikasi integrasi resmi dan persetujuan pemilik aplikasi BPJS.
- Tinjau privasi, keamanan, perangkat, serta kebijakan penggunaan kiosk.

### Fase 1 — Fondasi dan pasien umum

- Implementasikan UI kiosk, identifikasi pasien, integrasi SIMRS, pembuatan check-in, antrean, audit, timeout, dan alur eskalasi.
- Uji integrasi dan pemulihan transaksi di lingkungan non-produksi.

### Fase 2 — Asuransi dan BPJS

- Tambahkan validasi asuransi sesuai integrasi yang tersedia.
- Implementasikan verifikasi BPJS melalui API/adapter resmi bila akses tersedia.
- Jika belum tersedia, operasikan mekanisme bantuan petugas dan ukur waktu/volume eskalasi; jangan mengaktifkan automasi kredensial GUI sebagai jalan pintas.

### Fase 3 — Pilot, evaluasi, dan perluasan

- Jalankan pilot terbatas pada lokasi dan jam yang disepakati.
- Pantau keberhasilan, waktu penyelesaian, kegagalan integrasi, duplikasi, bantuan petugas, serta umpan balik.
- Putuskan perluasan setelah metrik, kontrol keamanan, dan kesiapan operasional memenuhi kriteria.

## 14. Risiko dan mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Aplikasi verifikasi eksternal tidak memiliki API/dukungan integrasi | BPJS tidak dapat diverifikasi secara seamless; muncul bottleneck petugas | Validasi akses sejak fase discovery; minta mekanisme resmi; siapkan eskalasi dan SOP manual. |
| Kredensial operator tersimpan/terpapar di kiosk | Akses tidak sah ke sistem penjamin dan risiko kebocoran data | Larang kredensial operator di kiosk; gunakan identitas layanan terotorisasi hanya jika didukung resmi; audit dan rotasi rahasia. |
| SIMRS atau jaringan tidak tersedia | Pasien tidak dapat menyelesaikan pendaftaran | Status gagal yang jelas, kode referensi, pemulihan idempoten, dan prosedur layanan manual. |
| Identitas pasien salah atau ambigu | Data pasien terekspos atau pendaftaran salah | Verifikasi beberapa atribut sesuai kebijakan, minimalkan informasi tampilan, eskalasi bila tidak cocok. |
| Pendaftaran ganda akibat retry | Antrean atau kunjungan ganda | Idempotency key, pemeriksaan status transaksi, dan rekonsiliasi. |
| Pasien kesulitan memakai kiosk | Waktu layanan meningkat atau pasien gagal mendaftar | Uji usability, bahasa sederhana, aksesibilitas, tombol bantuan, dan petugas pendamping. |
| Printer atau perangkat gagal | Bukti fisik tidak tersedia | Tampilkan kode/nomor antrean di layar dan dukung cetak ulang tanpa membuat transaksi baru. |

## 15. Keputusan terbuka

Keputusan berikut harus ditutup sebelum desain teknis final:

1. Rumah sakit, lokasi, layanan/poli, jam operasi, dan populasi pasien untuk pilot.
2. Apakah APM hanya melakukan check-in kunjungan terjadwal atau juga membuat pendaftaran/jadwal baru.
3. Atribut identitas pasien yang boleh digunakan, termasuk aturan pasien anak/wali dan pasien tanpa NIK.
4. Apakah transaksi pasien umum mensyaratkan pembayaran sebelum check-in, dan kanal pembayaran yang dipakai.
5. Perusahaan asuransi yang dicakup serta sumber validasi penjaminan.
6. Spesifikasi API (OpenAPI/Postman), autentikasi, endpoint, lingkungan uji, dan pemilik kontrak untuk SIMRS, asuransi, serta BPJS.
7. Dokumentasi kontrol GUI/SDK otomasi Frista dan prosedur aman mengambil kredensial dari Windows Credential Manager. Inspeksi awal menunjukkan field login tidak diekspos melalui accessibility tree; jangan gunakan otomasi ketikan global tanpa kontrol resmi yang dapat diverifikasi.
8. Untuk BPJS/Frista, kondisi yang wajib dialihkan ke petugas dan siapa yang bertanggung jawab melakukan verifikasi.
9. Apakah hasil transaksi dicetak, ditampilkan saja, atau juga dikirim melalui kanal digital.
10. Target ketersediaan, retensi audit, lokasi penyimpanan data, dan kebijakan keamanan/privasi rumah sakit.
11. Jumlah dan spesifikasi kiosk, perangkat pendukung, kebutuhan aksesibilitas, serta dukungan operasional.

## 16. Definisi istilah

- **APM**: Anjungan Pendaftaran Mandiri.
- **SIMRS**: Sistem Informasi Manajemen Rumah Sakit.
- **BPJS/JKN**: Jalur penjaminan Jaminan Kesehatan Nasional melalui BPJS Kesehatan.
- **Kiosk**: Perangkat layanan mandiri yang ditempatkan di area rumah sakit.
- **Idempotency**: Sifat operasi sehingga pengulangan permintaan yang sama tidak membuat transaksi baru yang tidak disengaja.

## 17. Referensi implementasi Rust

MVP teknis menggunakan Rust + egui sebagai aplikasi native Windows. Referensi berikut adalah panduan engineering proyek; detail integrasi API, penyimpanan kredensial, dan otomasi UI Frista tetap memerlukan validasi teknis/vendor.

- [Folder skills proyek](./.agents/skills) — indeks panduan engineering lokal.
- [rust-router](./.agents/skills/rust-router/SKILL.md) — panduan untuk menentukan skill dan referensi Rust yang relevan.
- [domain-web](./.agents/skills/domain-web/SKILL.md) — pertimbangan untuk backend/API HTTP, bila arsitektur menggunakannya.
- [m07-concurrency](./.agents/skills/m07-concurrency/SKILL.md) — pertimbangan async dan concurrency untuk integrasi I/O.
- [m11-ecosystem](./.agents/skills/m11-ecosystem/SKILL.md) — pertimbangan pemilihan crate dan integrasi ekosistem.
- [m06-error-handling](./.agents/skills/m06-error-handling/SKILL.md) — panduan propagasi dan pemetaan error, termasuk kegagalan layanan eksternal.
