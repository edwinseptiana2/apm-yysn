# Pedoman Desain UI/UX — APM Kiosk

Dokumen ini adalah acuan wajib untuk setiap perubahan antarmuka pengguna (UI/UX) pada aplikasi **Anjungan Pendaftaran Mandiri (APM)** berbasis Rust + `eframe`/`egui`. Pedoman ini mengacu pada [Issue #2](https://github.com/edwinseptiana2/apm-yysn/issues/2).

## Token Desain Kanonik (`src/main.rs`)

| Kategori | Token | Nilai | Penggunaan |
|---|---|---|---|
| Radius | `RADIUS_CARD_LG` | `16.0` | Kartu menu utama, kartu konten/overlay |
| Radius | `RADIUS_CARD_MD` | `12.0` | Strip informasi, kartu pintasan cepat, tombol navigasi, logo header |
| Radius | `RADIUS_CONTROL` | `8.0` | Input teks, tombol numpad, tombol utilitas header, tombol aksi di dalam kartu (`16 - 8 = 8`) |
| Spasi | `SPACE_XS` | `4.0` | Jarak sangat rapat di dalam satu elemen (ikon–label) |
| Spasi | `SPACE_SM` | `8.0` | Jarak antar elemen di dalam grup kecil (judul–deskripsi, antar tombol numpad) |
| Spasi | `SPACE_MD` | `12.0` | Jarak sedang (padding dalam tombol, margin strip informasi) |
| Spasi | `SPACE_LG` | `16.0` | Padding standar kartu, jarak antar grup ringan |
| Spasi | `SPACE_XL` | `24.0` | Jarak antar grup utama (hero–menu–scanner), padding kartu konten |
| Spasi | `SPACE_2XL` | `32.0` | Jarak antar kolom kartu menu utama, jarak input–numpad |
| Spasi | `SPACE_3XL` | `48.0` | Margin besar bila dibutuhkan pada layar sangat lebar |
| Ikon | `ICON_SM` | `20.0` | Ikon utilitas header (layar penuh, bahasa, beranda) |
| Ikon | `ICON_MD` | `24.0` | Ikon tombol navigasi |
| Ikon | `ICON_LG` | `32.0` | Ikon strip scanner dan kartu pintasan cepat |
| Ikon | `ICON_XL` | `48.0` | Ikon kartu menu utama dan header form |
| Ikon | `ICON_HERO` | `64.0` | Ikon layar sukses dan overlay informasi |

## 25 Pedoman Desain UI/UX

### I. Sudut membulat dan bentuk

1. Gunakan sudut membulat yang berbeda untuk komponen dengan ukuran berbeda.
2. Sesuaikan sudut membulat bagian dalam berdasarkan sudut membulat bagian luar dan jaraknya (`R_dalam ≈ R_luar - jarak`).
3. Jangan buat semua tombol dan label berbentuk kapsul.
4. Pertahankan sudut membulat yang seragam untuk komponen sejenis.

### II. Jarak dan ruang kosong

5. Utamakan jarak dalam piksel berikut: `4, 8, 12, 16, 24, 32, 48`.
6. Jarak di dalam grup lebih kecil daripada jarak antar grup.
7. Teks tidak boleh terlalu dekat dengan tepi kartu.
8. Hindari ruang kosong besar yang tidak bermakna.

### III. Perataan dan tata letak

9. Ratakan judul, teks isi, ikon, dan tombol dengan tepat.
10. Seragamkan ukuran ikon, ketebalan, dan jarak antarteks.
11. Bedakan tingkat menu dengan inden.
12. Jangan buat semua konten menjadi kartu berukuran sama.

### IV. Tipografi dan hierarki informasi

13. Setiap area harus memiliki fokus visual yang jelas.
14. Hindari membuat semua teks tebal sekaligus.
15. Perlemah teks pendukung, tetapi tetap harus jelas dan mudah dibaca.
16. Tonjolkan angka utama dan seragamkan cara perataannya.

### V. Warna dan dekorasi

17. Jangan menggunakan gradasi biru-ungu dan efek cahaya secara default.
18. Jangan beri latar belakang berwarna pada setiap ikon.
19. Kurangi penggunaan kartu di dalam kartu dan garis tepi berulang.
20. Buat bayangan lembut dan alami, hindari bayangan tebal.
21. Jangan hanya mengandalkan warna untuk membedakan status yang berbeda.

### VI. Daya pembeda produk

22. Hindari templat desain beranda yang seragam.
23. Tentukan gaya desain berdasarkan tujuan produk.
24. Gunakan konten nyata, jangan mengarang data dan fitur.
25. Jaga konsistensi merek, tipografi, dan gaya interaksi.

---

## Audit UI Saat Ini & Keputusan Perbaikan

Audit dilakukan terhadap seluruh layar APM (`Welcome`, `Identify`, `FristaProcess`, `Success`, `CheckQueue`, `IntegrationUnavailable`, `InfoOverlay`, header, footer, stepper, tombol navigasi, input & numpad).

| # | Kategori / Aturan | Temuan Sebelum Perbaikan | Keputusan Perbaikan |
|---|---|---|---|
| 1 | Radius berbeda per ukuran | Nilai radius tersebar secara ad-hoc (`18`, `16`, `14`, `12`, `10`). | Tetapkan konstanta `RADIUS_CARD_LG` (`16`), `RADIUS_CARD_MD` (`12`), `RADIUS_CONTROL` (`8`). |
| 2 | Radius dalam vs luar | Tombol di dalam `menu_card` memakai radius `10` pada padding `12`–`18`. | Gunakan `RADIUS_CONTROL` (`8.0`) di dalam `RADIUS_CARD_LG` (`16.0`) agar proporsi sudut konsentris rapi. |
| 3 | Hindari kapsul berlebihan | Tombol dan label sudah berbentuk persegi panjang membulat (hanya indikator stepper berbentuk lingkaran). | Pertahankan bentuk persegi panjang membulat untuk tombol/label. |
| 4 | Radius seragam komponen sejenis | `content_card` (`18`), `menu_card` (`16`), `FristaProcess` (`14`), `scanner` (`14`). | Seragamkan kartu utama ke `RADIUS_CARD_LG`, strip/kartu sekunder ke `RADIUS_CARD_MD`, kontrol ke `RADIUS_CONTROL`. |
| 5 | Skala spasi 4/8/12/16/24/32/48 | Banyak nilai di luar skala: `2`, `6`, `10`, `14`, `18`, `20`, `22`, `28`, `40`. | Selaraskan ke konstanta `SPACE_XS/SM/MD/LG/XL/2XL/3XL`. |
| 6 | Jarak dalam grup < antar grup | Jarak hero→kartu (`12`) dan kartu→scanner (`12`) sama/lebih kecil dari jarak antar kartu (`20`–`40`). | Naikkan jarak antar grup utama ke `SPACE_XL` (`24`), jarak dalam grup tetap `SPACE_XS`/`SPACE_SM` (`4`/`8`). |
| 7 | Teks tidak menempel tepi | Banner scanner hanya `8px` vertikal, kartu menu `12px` vertikal, hero `10px`. | Gunakan minimal `SPACE_LG` (`16`) horizontal dan `SPACE_MD`–`SPACE_LG` (`12`–`16`) vertikal. |
| 8 | Hindari ruang kosong besar | `extra_top` bisa mendorong konten turun sampai `72px` pada layar tinggi. | Batasi `extra_top` maksimal `SPACE_2XL` (`32`). |
| 9 | Perataan judul/isi/ikon/tombol | Layout `Identify` & `CheckQueue` memakai lebar tetap `400+28+226`, berisiko meluber di tablet. | Layout `Welcome`, `Identify`, `CheckQueue`, `Header`, dan `navigation_bar` difokuskan responsif untuk **desktop dan tablet** (lebar minimum `700×520`). |
| 10 | Ukuran ikon & ketebalan seragam | Ukuran ikon bervariasi (`20`, `24`, `26`, `34`, `36`, `48`, `52`, `64`, `72`, `96`). | Seragamkan dengan konstanta `ICON_SM` (`20`), `ICON_MD` (`24`), `ICON_LG` (`32`), `ICON_XL` (`48`), `ICON_HERO` (`64`). |
| 11 | Inden untuk tingkat menu | Baris pintasan sekunder sejajar persis dengan kartu menu utama tanpa pemisah/hierarki. | Tambahkan label sub-bagian `"Informasi & Bantuan"` dan inden halus untuk membedakan menu sekunder dari aksi utama. |
| 12 | Jangan semua jadi kartu sama | Beranda menampilkan 9 kotak putih berbingkai (hero, 4 menu, scanner, 3 pintasan). | Lepas kotak kartu pada Hero Greeting (tipografi langsung di atas latar); ubah banner scanner menjadi strip mint lembut tanpa bayangan/bingkai tebal; bedakan ukuran & bobot pintasan sekunder. |
| 13 | Fokus visual jelas per area | Judul header, hero, judul kartu, tombol, scanner, dan pintasan sama-sama tebal. | Naikkan fokus utama hero (`26` bold), turunkan bobot teks pendukung. |
| 14 | Hindari semua teks tebal | Deskripsi kartu, teks scanner, label pintasan cepat, dan kedua baris proses Frista semuanya bold/medium. | Gunakan regular untuk deskripsi & isi, medium untuk label sekunder/scanner, bold hanya untuk judul/aksi utama/angka. |
| 15 | Perlemah teks pendukung | Warna `BRAND_MUTED` sudah memiliki kontras baik terhadap putih (~5.8:1). | Pertahankan `BRAND_MUTED` dengan bobot regular/medium agar kontras hierarki tetap jelas dan mudah dibaca lansia. |
| 16 | Tonjolkan angka utama & rata | Jam header `22` bold, numpad `22` bold, input `20` bold. | Tonjolkan jam header (`24` bold, rata kanan) dan seragamkan angka input/numpad (`22` bold). |
| 17 | Tanpa gradasi biru-ungu / glow default | Tidak ada gradasi biru-ungu; terdapat *Shine Effect* putih lembut pada 4 kartu beranda (permintaan eksplisit pengguna). | Tidak menambah efek cahaya/gradasi default di komponen lain; pertahankan *Shine Effect* putih halus sesuai permintaan pengguna dengan jeda tenang `4.0s`. |
| 18 | Tanpa latar berwarna di tiap ikon | Ikon di kartu menu, scanner, pintasan, form, dan overlay sudah bersih tanpa latar berwarna. | Pertahankan tanpa menambahkan badge/kotak warna di belakang ikon. |
| 19 | Kurangi kartu-dalam-kartu & border berulang | Beranda memiliki 9 bingkai berulang; ke-4 kartu menu berbingkai aksen berwarna tebal `1.6px`. | Hapus bingkai pada hero & scanner; gunakan border netral halus `1.0px BRAND_BORDER` pada kartu menu (aksen warna muncul saat hover/fokus). |
| 20 | Bayangan lembut & alami | Bayangan sudah lembut (`alpha 12–14`). | Pertahankan dan seragamkan bayangan lembut (`alpha 10` normal, `alpha 18` hover). |
| 21 | Status tidak hanya lewat warna | Stepper sudah pakai centang/nomor + label; error validasi dan status Frista masih mengandalkan warna merah saja. | Tambahkan simbol/ikon + label status pada alert error (`⚠`), layar gagal (`⚠`), informasi (`ℹ`), dan badge langkah proses Frista. |
| 22 | Hindari templat beranda seragam | Susunan semua kotak putih seragam terlihat seperti templat generik. | Variasi hero terbuka (tanpa kotak), grid menu utama, strip scanner mint lembut, dan daftar pintasan sekunder berinden. |
| 23 | Gaya sesuai tujuan produk | Palet rumah sakit terang & target sentuh besar ramah lansia. | Pertahankan palet Emerald/Teal/Navy/Gold, target sentuh `>= 44px`, dan keterbacaan tinggi. |
| 24 | Konten nyata, tidak mengarang | Pesan sudah jujur menyatakan data menunggu integrasi SIMRS. | Pertahankan tanpa menambahkan data/fitur fiktif. |
| 25 | Konsistensi merek, tipografi, interaksi | Branding per-RS dari `.env` sudah aktif. | Pertahankan seluruh konfigurasi `.env` (`APM_RS_NAME`, `APM_HEADER_SUBTITLE`, `APM_FOOTER_TEXT`, `APM_LOGO_PATH`, `APM_WINDOW_ICON_PATH`). |

## Checklist Verifikasi Visual

Setiap perubahan UI wajib diuji dengan tangkapan layar nyata pada **2 ukuran perangkat target kiosk**:
- **Desktop** (mis. `1280×900` atau `1920×1080`)
- **Tablet** (mis. `800×880` – `820×1024`)

Periksa: sudut membulat, jarak, perataan, fokus visual, dekorasi, kepadatan informasi, warna, responsivitas desktop/tablet, dan daya pembeda produk.
