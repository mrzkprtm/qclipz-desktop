# Analisis Proyek QClipz

Dokumen ini menjelaskan isi repositori `qclipz-desktop`: apa yang dibuat, bagaimana bagian-bagiannya bekerja, alasan di balik keputusan teknisnya, dan apa yang masih perlu diperbaiki.

- **Versi yang dianalisis:** 0.9.3 (commit `28e2e51`, 28 November 2026)
- **Cara analisis:** membaca seluruh kode sumber, konfigurasi, skrip, dan dokumentasi; menjalankan `npm run build`; memeriksa hasil CI dan rilis di GitHub.
- **Yang tidak diuji:** aplikasinya sendiri tidak dijalankan, karena hanya bisa berjalan di Windows. Angka performa di dokumen ini berasal dari changelog dan komentar kode, bukan pengukuran ulang.

## Daftar isi

1. [Ringkasan](#1-ringkasan)
2. [Fitur](#2-fitur)
3. [Teknologi](#3-teknologi)
4. [Struktur repositori](#4-struktur-repositori)
5. [Arsitektur](#5-arsitektur)
6. [Alur perekaman dari awal sampai akhir](#6-alur-perekaman-dari-awal-sampai-akhir)
7. [Penangkapan video](#7-penangkapan-video)
8. [Penangkapan audio](#8-penangkapan-audio)
9. [Sinkronisasi dan penggabungan](#9-sinkronisasi-dan-penggabungan)
10. [Backend Rust](#10-backend-rust)
11. [Frontend React](#11-frontend-react)
12. [Kontrak frontend dan backend](#12-kontrak-frontend-dan-backend)
13. [Data dan file yang ditulis](#13-data-dan-file-yang-ditulis)
14. [Keamanan dan privasi](#14-keamanan-dan-privasi)
15. [Sistem desain](#15-sistem-desain)
16. [Build, pengujian, dan rilis](#16-build-pengujian-dan-rilis)
17. [Riwayat versi](#17-riwayat-versi)
18. [Temuan dan rekomendasi](#18-temuan-dan-rekomendasi)
19. [Panduan mengubah kode](#19-panduan-mengubah-kode)
20. [Glosarium](#20-glosarium)

---

## 1. Ringkasan

QClipz adalah perekam layar untuk Windows 10 (versi 2004 ke atas) dan Windows 11, 64-bit. Pengguna memilih layar, area, atau jendela, menekan tombol **ON AIR**, lalu mendapat file mp4 berisi gambar, suara sistem, dan suara mikrofon.

Aplikasi ini dibangun dengan Tauri 2. Antarmukanya React di dalam WebView2, logikanya Rust, dan perekaman gambarnya dikerjakan FFmpeg yang ikut dipasang oleh installer.

Tiga hal yang paling membentuk kodenya:

1. **Ringan di PC lama.** Target uji pembuatnya adalah laptop Intel i5 tahun 2011. Banyak keputusan, mulai dari preset encoder sampai kapan jendela dibuat, berasal dari sini.
2. **QClipz tidak boleh muncul di rekamannya sendiri.** Jendela utama, bar mengambang, border, dan hitung mundur disembunyikan dari penangkapan layar.
3. **Gambar dan suara harus sinkron.** Audio direkam terpisah dari FFmpeg, lalu disejajarkan memakai satu titik waktu yang sama.

Ukurannya kecil: sekitar 1.900 baris Rust, 1.370 baris TypeScript/TSX, dan 830 baris CSS.

## 2. Fitur

| Kelompok | Isi |
|---|---|
| Sumber | Satu layar, semua layar, area bebas, atau satu jendela |
| Area | Seret, geser, ubah ukuran; kunci rasio Free, 16:9, 9:16, 1:1, 4:3; lima ukuran siap pakai; geser per piksel dengan tombol panah |
| Video | Ukuran asli atau sisi pendek 2160/1440/1080/720/480; 24, 30, atau 60 fps; kursor bisa disembunyikan; H.264 mp4 |
| Audio | Suara sistem, mikrofon, atau keduanya; penguat otomatis untuk suara pelan |
| Hitung mundur | 1, 2, 3, 5, atau 10 detik; bisa dimatikan; dibatalkan berarti tidak ada file yang disimpan |
| Saat merekam | Bar mengambang berisi waktu dan tombol Stop; border merah di sekeliling area |
| Setelah merekam | Pratinjau, potong bingkai (crop) ke file baru, buka, tampilkan di folder, buang ke Recycle Bin |
| Umum | Nama file otomatis, pengaturan diingat, hanya satu instance yang berjalan |

**Crop di sini memotong bingkai gambar, bukan durasi.** Pemotongan durasi (trim) belum ada.

Yang belum ada menurut roadmap di README: jeda/lanjut, hotkey global, encoder perangkat keras (NVENC, Quick Sync, AMF), installer bertanda tangan, pemberitahuan pembaruan, ekspor GIF, dan perekaman jendela yang tertutup jendela lain.

### Pintasan keyboard

| Tempat | Tombol | Fungsi |
|---|---|---|
| Jendela utama | `Ctrl+R` | Mulai atau berhenti merekam |
| Overlay area | `R` | Langsung rekam area ini |
| | `Enter` atau klik ganda | Pakai area ini |
| | `Esc` atau klik kanan | Batal |
| | `F` | Seluruh layar |
| | `1` sampai `5` | Pilih rasio |
| | Panah | Geser 1 px; `Shift` = 10 px; `Ctrl` = ubah ukuran |

`Ctrl+R` hanya bekerja saat jendela utama sedang fokus, jadi bukan hotkey global.

## 3. Teknologi

| Lapisan | Teknologi | Versi terkunci |
|---|---|---|
| Kerangka desktop | Tauri | 2.12.4 |
| Bahasa backend | Rust edisi 2024 | stable, 1.88 ke atas* |
| Audio | cpal (WASAPI) | 0.18.2 |
| Plugin Tauri | dialog, opener, single-instance | 2.8.3, 2.7.2, 2.5.4 |
| UI | React | 19.3.1 |
| Bahasa UI | TypeScript | 6.0.3 |
| Bundler | Vite | 8.3.4 |
| Font | Barlow, Barlow Condensed (Fontsource) | 5.3.0 |
| Perekam dan encoder | FFmpeg sebagai program terpisah | 8.1.1 (gyan.dev, full build) |
| Installer | NSIS | lewat Tauri bundler |

\* Repo tidak mencantumkan `rust-version`. Angka 1.88 berasal dari pemakaian sintaks `if ... && let ...` (let chains).

Tidak ada router, pustaka state management, pustaka komponen, atau kerangka CSS. Pemanggilan Win32 juga ditulis tangan, tanpa crate `windows`.

## 4. Struktur repositori

```text
qclipz-desktop/
├── src/                      Frontend React
│   ├── main.tsx              Memilih tampilan sesuai jendela yang memuatnya
│   ├── App.tsx, App.css      Jendela utama: setup, rekam, review
│   ├── Selector.tsx, .css    Overlay pemilih area di setiap monitor
│   ├── Chrome.tsx, .css      Bar mengambang, hitung mundur, border
│   ├── icons.tsx             Ikon SVG
│   └── theme.css             Token desain dan kontrol bersama
├── src-tauri/                Backend Rust
│   ├── src/main.rs           Titik masuk; hanya memanggil run()
│   ├── src/lib.rs            Perintah, sesi rekam, mux, jendela bantu
│   ├── src/audio.rs          Penangkapan audio WASAPI
│   ├── src/win.rs            Binding Win32, DXGI, registry, GDI
│   ├── capabilities/         Izin Tauri untuk tiap jendela
│   ├── icons/, licenses/     Ikon aplikasi; lisensi yang ikut dipasang
│   ├── tauri.conf.json       Konfigurasi aplikasi, CSP, installer
│   └── tauri.dev.conf.json   Identitas terpisah untuk versi dev
├── scripts/setup-ffmpeg.ps1  Mengunduh dan memeriksa FFmpeg
├── docs/                     Catatan rilis, gambar, dokumen ini
├── .github/                  CI, templat issue dan pull request
├── .impeccable/              Catatan arah desain
├── README.md                 Dokumentasi pengguna
├── PRODUCT.md, DESIGN.md     Tujuan produk; sistem desain
└── CHANGELOG.md, CONTRIBUTING.md, SECURITY.md, CODE_OF_CONDUCT.md,
    LICENSE, THIRD_PARTY_NOTICES.md
```

`src-tauri/binaries/` (tempat FFmpeg), `dist/`, `node_modules/`, dan `target/` tidak masuk git.

## 5. Arsitektur

```mermaid
flowchart TB
    subgraph WV["WebView2 (React)"]
        MAIN["main<br/>jendela utama"]
        OVL["overlay-*<br/>satu per monitor"]
        BAR["recbar<br/>bar mengambang"]
        CD["countdown"]
        BRD["border"]
    end
    subgraph RS["Proses QClipz (Rust)"]
        CMD["lib.rs<br/>perintah dan sesi rekam"]
        AUD["audio.rs<br/>thread per track"]
        WIN["win.rs<br/>Win32, DXGI, registry"]
    end
    FF["ffmpeg.exe<br/>proses terpisah"]
    OUT[/"QClipz tanggal jam.mp4"/]

    MAIN -- "invoke" --> CMD
    OVL -- "finish_selection" --> CMD
    BAR -- "event stop" --> MAIN
    CMD -- "event" --> WV
    CMD --> WIN
    CMD --> AUD
    CMD -- "mulai / stop" --> FF
    FF --> TMPV[/"video sementara"/]
    AUD --> TMPA[/"audio PCM mentah"/]
    TMPV --> MUX["ffmpeg kedua<br/>mux saat stop"]
    TMPA --> MUX
    MUX --> OUT
```

### Satu bundel, lima jenis jendela

Semua jendela memuat `index.html` yang sama. Rust menyuntikkan objek `window.__QCLIPZ__` ke jendela bantu, dan `main.tsx` memilih komponen dari nilai `view`. Jendela utama tidak punya objek itu, sehingga menampilkan `App`.

| Label | Dibuat | Sifat |
|---|---|---|
| `main` | Saat aplikasi mulai | 1080×700, minimum 880×600 |
| `recbar` | 1,2 detik setelah mulai, tersembunyi | 440×56, transparan, tidak mengambil fokus |
| `countdown` | Sama | 220×220, transparan, klik menembusnya |
| `border` | Sama | Opak, dipotong jadi cincin 3 px, klik menembusnya |
| `overlay-<waktu>-<n>` | Saat pertama memilih area | Satu per monitor, dipakai ulang selama susunan monitor sama |

Jendela bantu dibuat sekali lalu hanya ditampilkan dan disembunyikan. Alasannya: setiap WebView baru menyalakan satu renderer browser, yang di PC lambat membuat layar tersendat sekitar satu detik. Di versi 0.9.1 ini terjadi tepat saat tombol rekam ditekan. Pembuatannya juga ditunda 1,2 detik agar jendela utama lebih cepat muncul.

### Kondisi jendela utama

`App.tsx` memakai satu nilai `phase`:

```mermaid
stateDiagram-v2
    [*] --> idle
    idle --> starting: record()
    starting --> recording: start_record berhasil
    starting --> idle: gagal
    recording --> stopping: stop()
    stopping --> review: file tersimpan
    stopping --> idle: dibatalkan atau gagal
    review --> saving: simpan hasil crop
    saving --> review
    review --> starting: rekam lagi
    review --> idle: kembali atau hapus
```

Hitung mundur bukan fase sendiri. Ia dihitung dari perbandingan waktu: selama `now < startedAt`, tampilannya hitung mundur.

## 6. Alur perekaman dari awal sampai akhir

```mermaid
sequenceDiagram
    actor U as Pengguna
    participant A as App.tsx
    participant R as lib.rs
    participant F as ffmpeg
    participant S as audio.rs

    U->>A: ON AIR / Ctrl+R
    A->>R: start_record(params)
    R->>R: validasi, tentukan area, catat waktu nol
    R-->>U: sembunyikan QClipz, tampilkan hitung mundur
    R->>S: buka track audio
    R->>F: spawn, tunggu 900 ms
    Note over R,F: kalau ffmpeg mati, coba metode berikutnya
    R-->>A: area, backend, startsAt
    R-->>U: tampilkan border dan bar
    Note over F: frame sebelum hitung mundur habis dibuang
    U->>A: Stop
    A->>R: stop_record
    R->>F: kirim "q", tunggu selesai
    R->>S: hentikan, isi senyap sampai akhir
    R->>F: ffmpeg baru: trim, mix, boost, mux
    R-->>A: path mp4
    A-->>U: layar review
```

### Memulai (`start_record`)

1. Tolak bila perekaman lain sedang dimulai (`starting`) atau berjalan (`active`), atau bila fps di luar 1–120.
2. Pada mode jendela: pulihkan jendela bila diminimalkan, bawa ke depan, tunggu 350 ms, lalu baca posisinya. Jendela yang melintasi dua layar dipotong ke layar yang memuat bagian terbesarnya.
3. Bulatkan lebar dan tinggi ke angka genap. Minimal 16×16.
4. Catat waktu nol (`Timeline::now()`), sembunyikan jendela utama bila diminta, dan tampilkan hitung mundur.
5. Buka track audio lebih dulu, lalu coba metode penangkapan video satu per satu.
6. Simpan sesi, lalu tampilkan border dan bar.

Nyala FFmpeg memakan waktu. Karena berlangsung di belakang hitung mundur, video dapat mulai tepat saat hitungan habis. Bila hitung mundur dimatikan, gambar pertama baru masuk setelah FFmpeg siap, sehingga ada jeda setelah tombol ditekan.

### Menghentikan (`stop_record`)

- **Saat hitung mundur masih berjalan:** semua file sementara dihapus dan hasilnya `null`.
- **Setelahnya:** FFmpeg diberi `q` agar mp4 ditutup dengan benar, track audio dihentikan, lalu file akhir disusun.

Menutup aplikasi saat merekam juga menyelesaikan file lewat jalur yang sama.

## 7. Penangkapan video

### Tiga metode, dicoba berurutan

```mermaid
flowchart TD
    A["Area rekaman"] --> B{"Muat di satu output GPU<br/>dan DDA berfungsi?"}
    B -- ya --> D["1. Desktop Duplication<br/>ddagrab"]
    B -- tidak --> C{"Muat di satu monitor?"}
    D -- gagal --> C
    C -- ya --> W["2. Windows Graphics Capture<br/>gfxcapture"]
    C -- tidak --> G["3. GDI<br/>gdigrab"]
    W -- gagal --> G
```

| Metode | Kelebihan | Kekurangan |
|---|---|---|
| Desktop Duplication (`ddagrab`) | Tercepat, tanpa tearing, menangkap konten GPU | Satu monitor; hanya dari GPU yang menggerakkan layar |
| Graphics Capture (`gfxcapture`) | Bekerja lintas GPU, menghormati jendela tersembunyi | Satu monitor; hanya mengirim frame saat layar berubah |
| GDI (`gdigrab`) | Hampir selalu jalan, bisa lintas monitor | Lambat, kursor berkedip, jendela QClipz tampak sebagai kotak hitam |

**Akibat praktisnya:** area yang melintasi dua monitor, termasuk pilihan **All screens** pada PC multi-monitor, selalu memakai GDI, yaitu metode paling lambat. Untuk menguranginya, bar Stop diletakkan di luar area bila ada tempat.

### Laptop dengan dua GPU

Di laptop Intel + NVIDIA/AMD, Windows sering menjalankan FFmpeg pada GPU diskret, padahal Desktop Duplication hanya jalan dari GPU yang menggerakkan layar. `ensure_dda()` menanganinya sekali setiap aplikasi dibuka:

1. Coba tangkap satu frame. Bila berhasil, selesai.
2. Bila gagal dan pengguna belum mengatur preferensi GPU untuk `ffmpeg.exe` milik QClipz, tulis `GpuPreference=1;` (hemat daya) ke registry pengguna.
3. Coba lagi. Bila tetap gagal, hapus pengaturan itu dan pakai metode lain.

Pengaturan yang dibuat sendiri oleh pengguna tidak pernah diubah.

### Susunan filter FFmpeg

Untuk Desktop Duplication, graf filternya kurang lebih:

```text
sws_flags=fast_bilinear;
ddagrab=output_idx=0:framerate=30:draw_mouse=1:offset_x=..:offset_y=..:video_size=1280x720,
setpts=(RTCTIME-<waktu nol>)/(TB*1000000),
select='gte(t\,3.000)',
hwdownload,format=bgra,
crop=trunc(iw/2)*2:trunc(ih/2)*2,
scale=...,
format=yuv420p
```

- `setpts` memberi cap waktu dari jam dinding, dihitung dari waktu nol yang juga dipakai audio.
- `select` membuang frame sebelum hitung mundur selesai. Hanya ada bila hitung mundur aktif.
- `crop` menjamin dimensi genap, syarat libx264 dengan yuv420p.
- `scale` hanya ada bila resolusi bukan Original.

Encoder: `libx264 -preset ultrafast -tune zerolatency -crf 23`. Menurut komentar kode, `zerolatency` menghemat sekitar 14% CPU dan `fast_bilinear` sekitar 12%.

### Prioritas dan umur proses

- Selain Desktop Duplication, FFmpeg berjalan di bawah prioritas normal agar aplikasi yang direkam tetap lancar. Desktop Duplication dikecualikan karena pada prioritas rendah ia bisa tidak pernah mendapat frame pertama.
- FFmpeg dimasukkan ke Windows Job Object. Bila QClipz mati mendadak, Windows ikut mengakhiri FFmpeg.

### Agar QClipz tidak ikut terekam

Jendela diberi `WDA_EXCLUDEFROMCAPTURE`. Border dibuat sebagai cincin opak lewat `SetWindowRgn`, bukan jendela transparan seluas area, sehingga compositor tidak perlu mencampur apa pun di atas konten yang direkam. Variabel lingkungan `QCLIPZ_CAPTURE_SELF=1` mematikan penyembunyian ini untuk keperluan tangkapan layar.

## 8. Penangkapan audio

Audio direkam di dalam proses QClipz lewat cpal, **bukan** oleh FFmpeg. Alasannya tercatat di kode: FFmpeg menyesuaikan kecepatan tangkapan layar dengan input audio langsung, sehingga di PC lambat video jatuh ke 3–8 fps (masalah versi 0.9.0).

| Track | Sumber | File sementara |
|---|---|---|
| Suara sistem | Loopback WASAPI dari perangkat keluaran bawaan | `<nama>.system.raw` |
| Mikrofon | Perangkat masukan yang dipilih berdasarkan nama | `<nama>.mic.raw` |

Setiap track punya satu thread yang menulis PCM mentah. Cara kerjanya:

- **Byte 0 berarti waktu nol.** Posisi setiap paket dihitung dari waktu penangkapannya, bukan waktu tibanya.
- **Selisih di bawah 20 ms dibiarkan** agar tidak timbul bunyi klik.
- **Celah diisi senyap.** WASAPI tidak mengirim paket saat tidak ada suara, jadi thread mengisi nol, tertinggal 250 ms dari waktu kini supaya paket terlambat masih muat.
- **Tumpang tindih dipotong** di bagian awal paket.
- **Perangkat dicabut saat merekam** tidak menghentikan rekaman; sisanya menjadi senyap.
- **Perangkat yang gagal dibuka** langsung dilaporkan saat mulai.

Format yang didukung: F32, F64, I16, dan I32.

## 9. Sinkronisasi dan penggabungan

Fungsi `end()` menyusun file akhir:

1. Baca waktu mulai video dari keluaran `ffmpeg -i`.
2. Potong setiap track audio pada titik itu (`atrim`), sehingga suara dan frame pertama mulai bersamaan.
3. Bila ada dua track, gabungkan dengan `amix` tanpa normalisasi.
4. Bila **Boost quiet audio** aktif, ukur kekerasan suara dengan `ebur128`, lalu naikkan menuju −16 LUFS. Kenaikan dibatasi 24 dB dengan limiter di 0,95. Suara tidak pernah dipelankan.
5. Tulis mp4: video disalin tanpa encode ulang, audio menjadi AAC 160 kbps stereo, dengan `+faststart`.
6. Hapus file sementara.

Changelog mencatat hasil ukur sinkronisasi dalam kisaran 50 ms.

Crop di layar review berbeda: video di-encode ulang (`libx264 -preset veryfast`) ke file baru, sedangkan audio disalin.

## 10. Backend Rust

### `lib.rs` (1.219 baris)

| Bagian | Isi |
|---|---|
| State `Recorder` | `active` (sesi berjalan), `starting`, `dda_broken`, `last` (satu-satunya file yang boleh dihapus) |
| `Session` | Proses FFmpeg, path, track audio, opsi boost, waktu mulai |
| Pembantu FFmpeg | `ffmpeg()`, `run_ffmpeg()`, `spawn_recorder()`, `log_tail()` |
| Pemilihan metode | `Backend`, `backends()`, `ensure_dda()`, `record_args()` |
| Siklus rekam | `begin()`, `finish()`, `end()`, `cancel()`, `boost_filter()` |
| Jendela bantu | `recbar()`, `border()`, `countdown_window()`, `open_recording_chrome()`, overlay |
| Perintah Tauri | 12 perintah, lihat [bagian 12](#12-kontrak-frontend-dan-backend) |
| Tes | 2 tes unit dan 2 tes yang diabaikan secara bawaan |

`ffmpeg()` memilih `ffmpeg.exe` di sebelah aplikasi; bila tidak ada, memakai yang ada di `PATH`.

### `audio.rs` (226 baris)

Berisi `Source`, `Track`, dan fungsi `run()` yang dijelaskan di [bagian 8](#8-penangkapan-audio).

### `win.rs` (471 baris)

| Kebutuhan | API Windows |
|---|---|
| Daftar jendela mirip Alt+Tab | `EnumWindows`, `DwmGetWindowAttribute` |
| Batas jendela tanpa tepi tak terlihat | `DWMWA_EXTENDED_FRAME_BOUNDS` |
| Sembunyi dari tangkapan | `SetWindowDisplayAffinity` |
| Urutan output untuk `ddagrab` | DXGI, lewat vtable COM |
| Daftar monitor | `EnumDisplayMonitors` |
| Recycle Bin | `SHFileOperationW` |
| Preferensi GPU | `RegGetValueW`, `RegSetKeyValueW`, `RegDeleteKeyValueW` |
| Umur dan prioritas FFmpeg | Job Object, `SetPriorityClass` |
| Border berbentuk cincin | `CreateRectRgn`, `CombineRgn`, `SetWindowRgn` |

File ini paling sensitif karena hampir seluruhnya `unsafe`. Nomor slot vtable dan tata letak struct harus persis sama dengan definisi Windows; tes unit memeriksa ukuran struct Job Object.

## 11. Frontend React

### `App.tsx` (815 baris)

Satu komponen besar memegang semua state jendela utama, ditambah `ScreenMap` untuk peta monitor. Isinya:

- **Pengaturan tersimpan** lewat hook `usePersisted`, yang menulis ke `localStorage`.
- **Peta layar** dengan skala sebenarnya di atas cuplikan desktop. Area bisa digambar langsung di peta.
- **Pemilih jendela** dengan pencarian nama aplikasi atau judul.
- **Panel kanan** untuk Output, Audio, dan Save to, dengan tombol ON AIR di bawah.
- **Layar review** dengan pemutar video dan alat crop.

`keepOnScreen()` memindahkan area tersimpan yang sudah tidak muat, misalnya karena monitor dicabut.

### `Selector.tsx` (329 baris)

Overlay transparan untuk menyeret area. Koordinat dalam CSS px diubah ke piksel fisik memakai `devicePixelRatio` dan posisi monitor, sehingga tetap tepat pada monitor dengan skala berbeda. Hanya satu monitor yang boleh memegang pilihan; overlay lain dikosongkan lewat event `selector-start`.

Ukuran siap pakai dikecilkan bila lebih besar dari layar. Contohnya, 1080×1920 tidak akan utuh pada monitor 1920×1080.

### `Chrome.tsx` (114 baris)

Berisi `RecBar`, `Countdown`, `Border`, serta fungsi `timecode` dan `secondsLeft` yang juga dipakai jendela utama.

## 12. Kontrak frontend dan backend

### Perintah (`invoke`)

| Perintah | Masukan | Hasil |
|---|---|---|
| `start_record` | `params` (di bawah) | `{ area, backend, startsAt }` |
| `stop_record` | – | Path mp4, atau `null` bila dibatalkan |
| `discard_recording` | – | Memindahkan rekaman terakhir ke Recycle Bin |
| `crop_and_save` | `params`: `inputPath`, `outputPath`, `x`, `y`, `width`, `height` | – |
| `list_audio_devices` | – | Nama mikrofon, bawaan Windows lebih dulu |
| `system_audio_device` | – | Nama perangkat keluaran, atau `null` |
| `list_windows` | – | `{ hwnd, title, exe, minimized }[]` |
| `snapshot_desktop` | – | Path JPG cuplikan desktop |
| `open_selector` | `aspect`, `current` | Membuka overlay |
| `finish_selection` | `selection` atau `null` | Menutup overlay |
| `open_in_shell` | `path` | Membuka folder atau mp4 |
| `show_main` | – | Menampilkan jendela utama |

Isi `params` untuk `start_record`: `outputPath`, `fps`, `area`, `windowHwnd`, `audioDevice`, `systemAudio`, `boostAudio`, `outputShortSide`, `drawMouse`, `showBorder`, `hideMain`, `countdownMs` (dibatasi 60 detik).

### Event

| Event | Dari → ke | Isi |
|---|---|---|
| `area-selected` | Rust → `main` | `{ area, aspect, record }` |
| `recbar` | `recbar` → `main` | `"stop"` |
| `recbar-start` | Rust → `recbar` | `{ startedAt, area }` |
| `countdown-start` | Rust → `countdown` | `{ endsAt }` |
| `selector-config` | Rust → overlay | Posisi monitor, rasio, area saat ini |
| `selector-start` | overlay → semua | Label overlay yang sedang dipakai |

Tipe di kedua sisi ditulis manual. Bila satu sisi berubah, sisi lain harus ikut diubah; kompiler tidak akan mengingatkan.

## 13. Data dan file yang ditulis

| Lokasi | Isi | Umur |
|---|---|---|
| `Videos\QClipz\QClipz YYYY-MM-DD HH-MM-SS.mp4` | Hasil rekaman; folder bisa diganti | Tetap |
| Sebelah hasil: `.part.mp4`, `.system.raw`, `.mic.raw` | File sementara | Dihapus setelah mux berhasil |
| `%TEMP%\qclipz-ffmpeg.log` | Log penangkapan terakhir | Ditimpa setiap rekaman |
| `%TEMP%\qclipz-snapshots\` | Satu cuplikan desktop untuk peta | Diganti setiap penyegaran |
| `localStorage`, awalan `qclipz.` | Pengaturan | Tetap |
| `HKCU\Software\Microsoft\DirectX\UserGpuPreferences` | Preferensi GPU untuk `ffmpeg.exe` | Tetap, hanya di PC yang membutuhkannya |

Kunci pengaturan: `mode`, `screen`, `area`, `aspect`, `fps`, `resolution`, `cursor`, `border`, `hide`, `countdown`, `countdownSecs`, `audio`, `systemAudio`, `boostAudio`, `audioDevice`, `folder`.

**Ruang disk:** audio mentah 48 kHz stereo F32 memakan sekitar 1,4 GB per jam untuk setiap track. Saat penggabungan, file sementara dan file akhir ada bersamaan.

## 14. Keamanan dan privasi

**Yang sudah baik**

- Kode aplikasi tidak membuat koneksi jaringan. Tidak ada akun, telemetri, atau pemeriksaan pembaruan.
- CSP ketat: skrip hanya dari aplikasi sendiri, koneksi hanya ke IPC Tauri.
- WebView hanya boleh membaca file yang diizinkan satu per satu saat berjalan; cakupan awalnya kosong.
- `open_in_shell` hanya menerima folder dan `.mp4`, sehingga UI tidak bisa menjalankan program.
- `discard_recording` tidak menerima path dari UI dan hanya memindahkan rekaman terakhir ke Recycle Bin.
- Izin Tauri dibatasi pada hal yang dipakai.

**Yang perlu diketahui**

- Installer belum ditandatangani, sehingga SmartScreen memberi peringatan. Catatan rilis menyertakan SHA-256.
- `start_record` dan `crop_and_save` menerima path keluaran apa pun dari UI dan menimpa file yang ada. Risikonya rendah selama UI hanya memuat kode sendiri.
- Cuplikan desktop terakhir tertinggal di `%TEMP%` setelah aplikasi ditutup dan dapat memuat informasi pribadi.
- WebView2 milik Microsoft dapat memperbarui dirinya sendiri, dan installer mengunduhnya bila belum ada.

**Lisensi:** kode QClipz MIT. FFmpeg berlisensi GPLv3, dijalankan sebagai program terpisah, dan kode sumbernya dilampirkan di setiap rilis. Font Barlow memakai SIL OFL.

## 15. Sistem desain

Temanya lampu *tally* kamera studio. Detail lengkap ada di [DESIGN.md](../DESIGN.md).

| Aturan | Arti |
|---|---|
| Hijau `#2bd46a` | Menyatakan keadaan: terpilih, aktif, siap. Tidak pernah mengisi tombol aksi |
| Merah `#ff2d3d` | Hanya untuk rekam, sedang merekam, berhenti, dan hover hapus |
| Merah tua `#c91726` | Latar untuk teks putih, karena kontrasnya cukup |
| Kuning `#ffb020` | Saran dan peringatan, selalu berupa teks |
| Abu-abu `n0`–`n9` | Satu rangkaian warna netral; kedalaman dari nada, bukan bayangan |
| Barlow Condensed | Untuk teks bergaya papan nama: merek, judul, ON AIR, waktu |
| Gerak | Perpindahan keras 90 ms; satu-satunya animasi adalah kedip lampu 380 ms |

Animasi lampu dimatikan bila sistem meminta gerak minimal. Tata letak utama adalah area kerja ditambah panel kanan 312 px, yang menyempit jadi 280 px di bawah lebar 1000 px.

## 16. Build, pengujian, dan rilis

### Menyiapkan lingkungan

Diperlukan Windows, Node 20.19+ atau 22.12+ (syarat Vite 8), Rust stable MSVC, dan prasyarat Tauri untuk Windows.

```bash
npm install
```

```bash
npm run setup:ffmpeg
```

```bash
npm run dev:app
```

| Perintah | Fungsi |
|---|---|
| `npm run build` | Periksa tipe dan build frontend (bisa di OS apa pun) |
| `npm run dev:app` | Jalankan versi dev dengan ID terpisah, bisa berdampingan dengan versi terpasang |
| `npm run check:release` | Jalankan dengan frontend hasil build dan CSP sebenarnya |
| `npm run tauri build` | Buat installer NSIS |
| `cargo test` di `src-tauri` | Jalankan tes unit |

### Pengujian

| Tes | Yang diperiksa |
|---|---|
| `picks_capture_methods_best_first` | Urutan metode penangkapan dan pemotongan area |
| `countdown_drops_frames_until_it_ends` | Argumen FFmpeg untuk hitung mundur |
| `job_limits_match_win32_layout` | Ukuran struct Win32 |
| `job_is_created` | Job Object dapat dibuat |
| `print_outputs` (diabaikan) | Mencetak output DXGI |
| `sync_probe` (diabaikan) | Merekam lewat jalur asli untuk mengukur fps dan sinkronisasi |

Belum ada tes frontend, tes logika penempatan audio, atau tes ujung ke ujung otomatis.

### CI

`.github/workflows/rust.yml` berjalan di `windows-latest` untuk push dan pull request ke `main`: build frontend, lalu `cargo build` dan `cargo test` dengan FFmpeg kosong sebagai pengganti. CI tidak membuat installer dan tidak menjalankan `cargo clippy`. Run terakhir, untuk commit 0.9.3, berhasil.

Rilis tidak diotomatisasi di repo ini. Nomor versi perlu diganti di `package.json`, `src-tauri/Cargo.toml`, dan `src-tauri/tauri.conf.json`, beserta kedua file lock.

### Hasil pemeriksaan untuk dokumen ini

`npm run build` berhasil: JS 269 kB (83 kB gzip) dan CSS 19 kB (5 kB gzip). Bagian Rust tidak dikompilasi di sini; buktinya adalah CI di atas.

## 17. Riwayat versi

| Versi | Tanggal rilis (UTC) | Inti perubahan |
|---|---|---|
| 0.9.0 | 15 Okt 2026 | Rilis publik pertama: tiga sumber, overlay area, Desktop Duplication, audio |
| 0.9.1 | 15 Okt 2026 | Audio dipindah keluar dari FFmpeg; fps kembali penuh; boost suara |
| 0.9.2 | 15 Okt 2026 | Jendela bantu dibuat di awal; border cincin; CPU turun sekitar 25%; ikon baru |
| 0.9.3 | 28 Nov 2026 | Hitung mundur; perbaikan laptop dua GPU; Graphics Capture; buka lebih cepat |

Keempatnya ditandai *pre-release* di GitHub.

## 18. Temuan dan rekomendasi

Temuan berasal dari pembacaan kode dan belum direproduksi di Windows.

### Prioritas tinggi

**1. FFmpeg yang mati di tengah rekaman tidak terdeteksi.** Setelah pemeriksaan 900 ms di awal (`spawn_recorder`), tidak ada yang memantau prosesnya. Bila disk penuh atau penangkapan gagal di menit kelima, waktu tetap berjalan dan pengguna baru tahu saat menekan Stop.
*Saran:* periksa `try_wait()` secara berkala, lalu hentikan dan beri tahu pengguna.

**2. Rekaman kemungkinan besar hilang bila QClipz mati mendadak.** Video sementara adalah mp4 biasa, yang indeksnya baru ditulis saat ditutup. Job Object mengakhiri FFmpeg seketika, jadi file itu umumnya tidak bisa diputar.
*Saran:* tulis file sementara sebagai MKV atau mp4 terfragmentasi, lalu tawarkan pemulihan saat aplikasi dibuka lagi.

**3. File sementara tertinggal setelah kegagalan.** Bila FFmpeg atau mux gagal, `.part.mp4` dan `.raw` dibiarkan tanpa pemberitahuan. Ini berguna untuk penyelamatan, tetapi ukurannya bisa bergiga-giga.
*Saran:* sebutkan lokasinya di pesan galat, dan tawarkan coba lagi atau hapus.

### Prioritas sedang

**4. Tautan "latest release" tidak menuju rilis.** Semua rilis ditandai pre-release, sehingga `/releases/latest` dialihkan ke daftar rilis.
*Saran:* tandai satu rilis sebagai *latest*, atau tautkan langsung ke `/releases`.

**5. Skrip setup FFmpeg tidak memeriksa `gfxcapture`.** Padahal itu metode cadangan pertama. Build tanpa filter ini akan langsung jatuh ke GDI tanpa peringatan.
*Saran:* tambahkan pemeriksaan `gfxcapture` di `setup-ffmpeg.ps1`.

**6. Build FFmpeg dari skrip berbeda dari yang dicatat di lisensi.** Skrip mengunduh *essentials* versi terbaru, sementara `THIRD_PARTY_NOTICES.md` mencatat *full build* 8.1.1. Bila installer dibuat dari hasil skrip, catatan lisensi dan kode sumber terlampir bisa tidak cocok.
*Saran:* kunci versi dan jenis build di skrip.

**7. All screens memakai GDI tanpa pemberitahuan.** Pengguna multi-monitor mendapat metode paling lambat, dan bar Stop bisa terekam sebagai kotak hitam.
*Saran:* tampilkan catatan singkat di UI. Nilai `backend` sudah dikembalikan `start_record`, tetapi belum dipakai.

**8. Cakupan tes sempit.** Logika yang paling rawan, yaitu penempatan audio di `audio.rs` serta perhitungan area di `Selector.tsx` dan `App.tsx`, belum diuji.
*Saran:* pisahkan `place`/`pad` menjadi fungsi murni, tambahkan Vitest untuk perhitungan geometri, dan jalankan `cargo clippy` di CI.

### Prioritas rendah

**9. Dokumentasi yang tertinggal**

- `CONTRIBUTING.md` masih meminta FFmpeg dengan `dshow`, padahal DirectShow tidak dipakai sejak 0.9.1, dan belum menyebut `npm run setup:ffmpeg`.
- `PRODUCT.md` belum menyebut Windows Graphics Capture.
- `docs/screenshot.png` masih menampilkan "Minimize QClipz while recording" dan belum memuat hitung mundur.
- README menulis "Node 20+", sedangkan Vite 8 membutuhkan 20.19+ atau 22.12+.

**10. Peringatan 60 fps bersifat umum.** Teksnya "can drop frames on this PC", tetapi hanya dihitung dari luas area, bukan kemampuan PC.

**11. Mikrofon dikenali dari nama.** Dua perangkat dengan nama sama tidak bisa dibedakan; yang pertama selalu dipakai.

**12. Resolusi bisa memperbesar gambar.** Memilih 2160p untuk area kecil menaikkan ukuran file tanpa menambah detail.

**13. Preferensi GPU tertinggal setelah uninstall.** Konfigurasi installer tidak memuat langkah untuk menghapus nilai registry yang dibuat QClipz.

**14. `lib.rs` dan `App.tsx` menampung banyak tanggung jawab.** Masih terbaca untuk ukuran sekarang. Bila fitur jeda atau encoder perangkat keras ditambahkan, pecah dulu menjadi modul seperti `capture`, `mux`, dan `windows`, serta komponen `Review` dan `SettingsRail`.

### Kekuatan proyek

- Penanganan kegagalan berlapis, dari tiga metode penangkapan sampai pesan galat yang memuat baris log terakhir.
- Komentar kode menjelaskan alasan dan gejala yang pernah terjadi, bukan sekadar mengulang kode.
- Dependensi sedikit, dengan batas keamanan yang jelas.
- Dokumentasi pengguna, desain, lisensi, dan perubahan lengkap untuk proyek seukuran ini.

## 19. Panduan mengubah kode

| Ingin mengubah | Mulai dari |
|---|---|
| Pilihan fps, resolusi, atau hitung mundur | Konstanta di awal `src/App.tsx` |
| Rasio atau ukuran siap pakai | `ASPECTS` dan `PRESETS` di `src/Selector.tsx` |
| Encoder atau kualitas | `record_args()` di `lib.rs` |
| Urutan metode penangkapan | `backends()` dan tesnya |
| Mix, boost, atau format audio akhir | `end()` dan `boost_filter()` |
| Tampilan bar dan hitung mundur | `src/Chrome.tsx`; ukuran jendelanya di `lib.rs` |
| Warna dan kontrol | `src/theme.css`, ikuti `DESIGN.md` |
| Menambah perintah | Tulis fungsi `#[tauri::command]`, daftarkan di `generate_handler!`, panggil dengan `invoke` |
| Menambah jendela | `helper_window()`, `main.tsx`, dan daftar `windows` di `capabilities/default.json` |

Hal yang mudah merusak perekaman:

- Jangan memasukkan audio langsung ke proses FFmpeg perekam.
- Jangan membuat WebView baru saat rekaman dimulai.
- Jangan menurunkan prioritas FFmpeg pada Desktop Duplication.
- Jaga ukuran video tetap genap.
- Panggil `exclude()` untuk setiap jendela baru yang tampil selama merekam.

## 20. Glosarium

| Istilah | Arti |
|---|---|
| **DDA** | Desktop Duplication API, cara tercepat Windows menyalin isi layar |
| **WGC** | Windows Graphics Capture, API tangkapan layar yang lebih baru |
| **GDI** | Antarmuka grafis lama Windows, dipakai sebagai cadangan terakhir |
| **WASAPI loopback** | Merekam suara yang sedang diputar tanpa perangkat tambahan |
| **Mux** | Menggabungkan video dan audio ke satu file |
| **LUFS** | Satuan kekerasan suara menurut pendengaran; −16 umum untuk video daring |
| **Sidecar** | Program terpisah yang ikut dipasang bersama aplikasi Tauri |
| **HWND** | Nomor pengenal jendela di Windows |
| **Piksel fisik** | Piksel layar sebenarnya, sebelum skala tampilan Windows |
| **Job Object** | Fitur Windows untuk mengikat umur sekelompok proses |
| **CSP** | Aturan yang membatasi sumber skrip dan koneksi di halaman web |
