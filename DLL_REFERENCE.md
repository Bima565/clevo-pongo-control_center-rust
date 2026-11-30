# Referensi Lengkap DLL Clevo / Axioo Pongo Control Center (`CC40`)

Seluruh file DLL native `x64` yang dibutuhkan untuk membangun ulang Control Center di Rust sudah disalin ke folder [`dlls/`](./dlls). Total ada **16 file DLL** (13 DLL hardware OEM Clevo/Insyde + 3 DLL C++ Runtime). Kamu tidak perlu membawa puluhan DLL `.NET` / `WPF` bawaan `CC40` karena semuanya murni dipakai antarmuka lama.

Catatan prasyarat sistem: DLL di bawah berkomunikasi dengan driver kernel Windows **`AcpiBridge.sys`** (`CLEVO-acpibridge1.inf`) dan Windows Service **`CCDCHUService`** (`DCHUService.exe`) yang sudah terpasang dan berjalan otomatis di laptopmu.

---

## Pemetaan Fitur UI Control Center (Sesuai Laptopmu: i7-12650H + RTX 2050)

Saat aplikasi `CC40.exe` dan daemon `FnKey.exe` berjalan di laptopmu, berikut pembagian DLL dan API yang menangani tiap elemen di layar:

| Bagian di Layar Control Center | DLL / API yang Menangani | Keterangan Teknis |
| :--- | :--- | :--- |
| **Mode Daya** (`Performance`, `Entertainment`, `Power Saving`, `Quiet`) | `InsydeDCHU.dll` + `powerlife.dll` | Mengirim command profil termal ke EC/BIOS lewat `SetDCHU_Data` dan mengganti skema daya Windows lewat `powerlife.dll`. |
| **FAN Speed Control** (`Automatic`, `Maximum`, `Custom`, RPM & `%` CPU/GPU Fan) | `InsydeDCHU.dll` | Membaca RPM kipas dan suhu dari EC RAM (`GetDCHU_Data_Buffer` / `GetDCHU_Data_Integer`) serta menulis kurva kipas manual (`SetDCHU_Data`). |
| **CPU Clock Speed & Usage** (`2655 MHz`, `11 %`) | `GetCurrentCpuSpeed.dll` + Windows PDH | `GetBaseSpeed()` mengambil base clock via WMI, dikali rasio `GetProcessorPerformance()` dari `pdh.dll`. |
| **CPU Temperature** (`55 °C`) | `InsydeDCHU.dll` | Dibaca langsung dari register sensor termal Embedded Controller (EC). |
| **GPU Clock, Temp, Usage & OC** (`RTX 2050: 210 MHz, 50 °C, 0 %`) | `NVGPU_DLL.dll` + `InsydeDCHU.dll` | `NVGPU_DLL.dll` membungkus `nvapi64.dll` milik driver NVIDIA untuk baca clock, suhu, utilisasi, hingga overclock/lock frekuensi. |
| **Memory & Storage** (`73% 16GB`, `84% 94GB`) | Win32 API standar (`psapi.dll` / `kernel32.dll`) | Tidak pakai DLL khusus OEM; di Rust cukup pakai crate `sysinfo` atau `windows-sys` (`GlobalMemoryStatusEx`, `GetDiskFreeSpaceExW`). |
| **Preference** (`Win key lock`, `Swap Win-Fn`, `Fn-key Lock`, `Touch Pad`, `Camera`) | `InsydeDCHU.dll` | Mengubah bit flag fitur di EC/BIOS lewat `SetDCHU_Data` dan menyimpan state di `WriteAppSettings`. |
| **Preference: `Airplane`** | `InsydeAirplanemodehid.dll` | Memanggil `SetAirplaneMode(state)` ke virtual HID radio switch Insyde. |
| **Preference: `Caps Lock`, `Num Lock`, `Scr Lock`** | Win32 `user32.dll` (`GetKeyState` / `keybd_event`) | Membaca dan memicu tombol indikator standar Windows. |
| **Blue Light Filter** (Slider bawah kanan) | Win32 `gdi32.dll` (`GetDeviceGammaRamp` / `SetDeviceGammaRamp`) | Mengurangi kurva warna biru langsung di gamma ramp layar tanpa DLL khusus. |
| **Shortcut Audio / Beep Mute** | `audio10ec.dll` + Windows CoreAudio | `audio10ec.dll` mematikan PC beep pada chip Realtek (`VEN_10EC`); volume/mic utama menggunakan Windows WASAPI/CoreAudio. |
| **Tab 2: LED Keyboard / Lightbar** | `InsydeDCHU.dll` (**Terverifikasi di Pongo 725**) | Di Axioo Pongo 725, RGB keyboard 100% dikendalikan lewat `InsydeDCHU.dll` (`SetDCHU_Data(103, [g, r, b, 0xF0], 4)` + `WriteAppSettings` page `2`, offset `81` & `32`), **bukan** lewat `perkey_api.dll`, `LineLEDAPI.dll`, atau `HID_Device.dll`. |
| **Tab 3: FlexiKey (Makro Keyboard & Mouse)** | `kb.dll` + `HKFltrLib.dll` | Mengirim aturan remap tombol, teks ekspres, dan makro ke filter driver keyboard Insyde/Clevo. |

---

## Ringkasan 16 File di Dalam Folder `dlls/`

| Nama File | Ukuran | Status Kebutuhan di Pongo | Peran Singkat |
| :--- | ---: | :--- | :--- |
| `InsydeDCHU.dll` | 2434 KB | **Wajib Utama (Aktif di memori)** | Jembatan komunikasi utama ke driver ACPI/WMI & EC Clevo. |
| `GetCurrentCpuSpeed.dll` | 18 KB | **Wajib (Aktif di memori)** | Pembaca base clock & rasio kecepatan real-time CPU. |
| `powerlife.dll` | 2475 KB | **Wajib (Aktif di `FnKey`)** | Pengelola lengkap Power Plan Windows, aksi tutup layar (lid), sleep, dan baterai. |
| `GetProductdll.dll` | 2558 KB | **Wajib (Aktif di `FnKey`)** | Pendeteksi ID motherboard Clevo, PCI ID, touchpad, dan docking. |
| `audio10ec.dll` | 2582.5 KB | **Aktif di `FnKey`** | Pengendali mute beep codec audio Realtek. |
| `NVGPU_DLL.dll` | 817.8 KB | **Sangat Disarankan (GPU RTX)** | Wrapper NvAPI untuk pantau clock/suhu/usage & tuning GPU NVIDIA. |
| `PCFapi.dll` | 1756.8 KB | Opsional (Tuning GPU lanjut) | Pengatur tabel NVIDIA Dynamic Boost / Platform Controller Framework. |
| `InsydeAirplanemodehid.dll` | 2561.5 KB | Opsional (Tombol Airplane) | Pengendali mode pesawat via perangkat HID Insyde. |
| `kb.dll` | 2564 KB | Opsional (Khusus fitur FlexiKey) | API tingkat atas pembuat makro keyboard & mouse. |
| `HKFltrLib.dll` | 446.9 KB | Opsional (Dependensi wajib `kb.dll`) | Library tingkat rendah komunikasi ke driver filter hotkey Insyde. |
| `HID_Device.dll` | 1292.5 KB | Opsional (Perangkat LED HID) | Pembungkus generik baca/tulis paket USB HID berdasarkan `VID` & `PID`. |
| `perkey_api.dll` | 114 KB | Opsional (Hanya laptop Per-Key RGB) | Kontrol lampu per tombol untuk chip ITE 8910 (`VID_048D&PID_8910`). |
| `LineLEDAPI.dll` | 144.5 KB | Opsional (Hanya laptop dengan Lightbar) | Kontrol lampu lightbar sasis untuk chip ITE 8297 (`VID_048D&PID_8297`). |
| `msvcp140.dll` | 558.4 KB | **Wajib Pendamping Runtime** | Standard C++ Library runtime untuk `GetCurrentCpuSpeed.dll`. |
| `vcruntime140.dll` | 95.4 KB | **Wajib Pendamping Runtime** | Visual C Runtime utama (`x64`). |
| `vcruntime140_1.dll` | 48.5 KB | **Wajib Pendamping Runtime** | Handler exception C++ x64 tambahan untuk `GetCurrentCpuSpeed.dll`. |

---

## Penjelasan Detail Semua DLL & Seluruh Fungsi Ekspornya

Di bawah ini adalah rincian setiap DLL OEM beserta penjelasan **semua fungsi yang diekspor** di dalam tabel PE-nya. Konvensi pemanggilan (`extern "system"` vs `extern "C"`) ditulis sesuai hasil verifikasi metadata P/Invoke.

---

### 1. `InsydeDCHU.dll` (6 Fungsi — ABI: `extern "system"`)
DLL paling vital di seluruh aplikasi. Tugasnya menerjemahkan panggilan fungsi biasa menjadi transaksi WMI/ACPI ke `CCDCHUService` dan `AcpiBridge.sys` untuk membaca/menulis EC (Embedded Controller) Clevo serta menyimpan state konfigurasi DCHU di registry/driver.

Signature FFI Rust yang terverifikasi:
```rust
unsafe extern "system" {
    fn GetDCHU_Data_Integer(cmd: i32, out_data: *mut i32) -> i32;
    fn GetDCHU_Data_Buffer(cmd: i32, out_buf: *mut u8) -> i32;
    fn SetDCHU_Data(cmd: i32, in_buf: *const u8, buf_len: i32) -> i32;
    fn SetDCHU_DataEx(cmd: i32, in_buf: *const u8, buf_len: i32, out_buf: *mut u8) -> i32;
    fn ReadAppSettings(page: i32, offset: i32, len: i32, out_buf: *mut u8) -> i32;
    fn WriteAppSettings(page: i32, offset: i32, len: i32, in_buf: *const u8) -> i32;
}
```

Daftar seluruh fungsi:
1. **`#1 GetDCHU_Data_Integer`**: Membaca nilai integer 32-bit dari metode ACPI/WMI Clevo berdasarkan kode `cmd` (misalnya baca status fitur, versi EC, mode aktif).
2. **`#2 GetDCHU_Data_Buffer`**: Membaca blok byte mentah (buffer paket WMI/EC, seperti tabel RPM kipas, suhu CPU/GPU, atau blok register EC) berdasarkan `cmd`.
3. **`#3 ReadAppSettings`**: Membaca pengaturan aplikasi yang tersimpan pada halaman (`page`), posisi (`offset`), dan panjang byte (`len`) di penyimpanan driver DCHU (dipakai untuk mengingat mode daya terakhir, status Win-lock, warna lampu, dll.).
4. **`#4 WriteAppSettings`**: Menulis/menyimpan byte pengaturan aplikasi ke halaman dan offset penyimpanan driver DCHU agar tetap bertahan setelah reboot.
5. **`#5 SetDCHU_Data`**: Mengirim perintah tulis beserta array byte `in_buf` sepanjang `buf_len` ke ACPI/EC tanpa mengambil buffer balikan (dipakai untuk set mode kipas Auto/Max/Custom, ganti Power Mode, toggle Camera/Touchpad/Fn-Lock, dan set warna LED EC).
6. **`#6 SetDCHU_DataEx`**: Sama seperti `SetDCHU_Data`, tetapi sekaligus menerima respons buffer balikan pada `out_buf` dalam satu transaksi sinkron (dipakai saat membaca alamat spesifik EC RAM lewat sub-command).

Catatan terverifikasi di **Axioo Pongo 725** (dari [insyde.rs](file:///E:/POrjek/Keyboard-effect/src/hardware/insyde.rs)):
- Set warna RGB Keyboard: `SetDCHU_Data(103, &[g, r, b, 0xF0], 4)` (`103` = `0x67`).
- Simpan warna ke state DCHU: `WriteAppSettings(2, 81, 3, &[r, g, b])` dan `WriteAppSettings(2, 32, 1, &[8])`.
- Artinya untuk Pongo 725, DLL RGB USB (`perkey_api.dll`, `LineLEDAPI.dll`, `HID_Device.dll`) tidak terpakai untuk keyboard bawaan—cukup `InsydeDCHU.dll` saja.

---

### 2. `GetCurrentCpuSpeed.dll` (3 Fungsi — ABI: `extern "system"`)
DLL kecil berbahasa C++ yang menghubungi WMI (`ROOT\CIMV2`) dan Windows Performance Data Helper (`pdh.dll`) untuk menghitung kecepatan clock efektif prosesor secara real-time (seperti angka `2655 MHz` pada layar). Membutuhkan `msvcp140.dll`, `vcruntime140.dll`, dan `vcruntime140_1.dll`.

Daftar seluruh fungsi:
1. **`#1 GetBaseSpeed`** (`() -> i32`): Mengambil frekuensi dasar (Base Clock dalam MHz) prosesor dari `Win32_Processor` WMI.
2. **`#2 GetCpuSpeed`** (`() -> i32` / `f64`): Mengambil pembacaan kecepatan clock CPU langsung dalam satu panggilan.
3. **`#3 GetProcessorPerformance`** (`() -> f64`): Membaca counter PDH `\Processor Information(_Total)\% Processor Performance` (rasio turbo terhadap base clock; dikalikan `GetBaseSpeed` oleh `CC40.exe` untuk menampilkan MHz aktual saat boost maupun idle).

---

### 3. `GetProductdll.dll` (8 Fungsi — ABI: `extern "system"`)
Digunakan saat inisialisasi untuk mengenali identitas hardware laptop (apakah benar sasis Clevo, kode board PCI, ada/tidaknya sensor sidik jari, touchpad ELAN, atau docking station).

Daftar seluruh fungsi:
1. **`#1 GetProductID`**: Mengambil string/kode ID model produk laptop dari DMI/WMI.
2. **`#2 GetProductID_PCI`**: Membaca Subsystem ID (SSID/SVID) dari bus PCI lewat `SETUPAPI.dll` untuk mengenali varian board Clevo secara presisi.
3. **`#3 GetDocking`**: Mengecek apakah laptop sedang terhubung ke docking station Clevo.
4. **`#4 GetFinger`**: Mengecek keberadaan perangkat sensor fingerprint tipe standar.
5. **`#5 GetFinger1`**: Mengecek keberadaan perangkat sensor fingerprint varian alternatif.
6. **`#6 GetELANTouchPad`**: Mengecek apakah perangkat touchpad yang terpasang adalah ELAN Touchpad.
7. **`#7 GetATI7970M`**: Pemeriksaan kompatibilitas warisan (legacy) untuk GPU diskrit AMD seri lama.
8. **`#8 CheckClevo`**: Memvalidasi apakah vendor BIOS/motherboard merupakan produk OEM Clevo yang sah.

---

### 4. `InsydeAirplanemodehid.dll` (1 Fungsi — ABI: `extern "system"`)
Menangani pengaktifan dan penonaktifan Airplane Mode melalui driver HID Radio Switch milik Insyde (tombol `Airplane` di kotak Preference maupun kombinasi Fn+Airplane).

Daftar seluruh fungsi:
1. **`#1 SetAirplaneMode`** (`(state: i32) -> bool`): Mengubah status Airplane Mode (`0` = nonaktif, `1` = aktif) dan mengembalikan status keberhasilannya.

---

### 5. `audio10ec.dll` (1 Fungsi — ABI: `extern "system"`)
Dipakai oleh `FnKey.exe` pada laptop dengan chip audio Realtek (`PCI\VEN_10EC`) untuk membisukan bunyi beep sistem/speaker internal ketika pengguna menekan tombol mute.

Daftar seluruh fungsi:
1. **`#1 pc_beep_Mute`**: Mengatur status mute/unmute pada jalur PC Beep codec audio Realtek.

---

### 6. `NVGPU_DLL.dll` (51 Fungsi Bernama — ABI: `extern "system"`)
Pembungkus lengkap `nvapi64.dll` (termasuk fungsi internal `nvapi_QueryInterface`) untuk membaca sensor dan melakukan tuning pada GPU NVIDIA (seperti GeForce RTX 2050 di laptopmu).

Signature utama yang dipakai `ControlGPU.exe`:
```rust
unsafe extern "system" {
    fn InitGPU_API() -> i32;
    fn CloseGPU_API() -> i32;
    fn Get_GPU_TotalNumber() -> i32;
    fn Set_GPU_Number(gpu_idx: i32) -> i32;
    fn Get_NVDeviceID(gpu_idx: i32) -> i32;
    fn Get_GPU_Base_Clock() -> i32;
    fn Set_CoreOC(gpu_idx: i32, offset_mhz: i32) -> i32;
    fn Set_MEMOC(gpu_idx: i32, offset_mhz: i32) -> i32;
    fn Lock_Frequency(gpu_idx: i32, freq_mhz: i32) -> i32;
    fn SetThermalLimit(gpu_idx: i32, temp_c: i32) -> i32;
}
```

Daftar seluruh 51 fungsi (dikelompokkan berdasarkan tugasnya):

**Inisialisasi & Identitas GPU:**
1. **`#1 InitGPU_API`**: Menginisialisasi NvAPI (`NvAPI_Initialize`) dan mendeteksi handle GPU fisik NVIDIA. Wajib dipanggil pertama kali.
2. **`#21 CloseGPU_API`**: Menutup sesi penggunaan NvAPI.
3. **`#24 Get_GPU_TotalNumber`**: Mengembalikan jumlah GPU fisik NVIDIA yang terdeteksi.
4. **`#25 Set_GPU_Number`**: Memilih indeks GPU aktif yang akan dibaca/diatur oleh fungsi-fungsi berikutnya.
5. **`#20 Get_GPU_name`**: Mengambil nama model GPU (contoh: `NVIDIA GeForce RTX 2050`).
6. **`#28 Get_GPU_name2`**: Varian pembacaan string nama GPU kedua.
7. **`#36 Get_NVDeviceID`**: Mengambil PCI Device ID milik GPU NVIDIA pada indeks tertentu.
8. **`#48 Check_NVStatus`**: Mengecek apakah GPU NVIDIA sedang aktif/siap diakses (bukan sedang tidur D3cold/Optimus off).
9. **`#52 Get_ConnectActive`**: Mengecek apakah ada layar aktif yang terhubung langsung ke GPU NVIDIA.
10. **`#49 Drvier_version`**: Mengambil nomor versi driver NVIDIA yang terpasang (ejaan asli di DLL memang `Drvier_version`).
11. **`#50 VBIOS_version`**: Mengambil string versi VBIOS GPU NVIDIA.

**Monitoring Clock, P-State, Suhu, Tegangan, & Utilisasi:**
12. **`#2 Get_GPU_Pstate`**: Membaca Performance State (P-state, misal P0, P8) GPU saat ini.
13. **`#15 Get_GPU_Pstate_Freq`**: Membaca frekuensi pada P-state tertentu.
14. **`#3 Get_GPU_F`**: Membaca frekuensi kerja aktual GPU saat ini.
15. **`#4 Get_GPU_LF`**: Membaca frekuensi terkunci (locked frequency) terakhir.
16. **`#5 Get_GPU_setF`**: Membaca nilai target frekuensi yang disetel.
17. **`#6 Get_GPU_Volt`**: Membaca voltase core GPU saat ini (`NvAPI_GPU_ClientVoltRailsGetStatus`).
18. **`#7 Get_GPU_Graphics_Clock`**: Membaca kecepatan Graphics/Core Clock saat ini (MHz).
19. **`#8 Get_GPU_Memory_Clock`**: Membaca kecepatan VRAM/Memory Clock saat ini (MHz).
20. **`#9 Get_GPU_Processor_Clock`**: Membaca kecepatan Shader/Processor Clock GPU.
21. **`#11 Get_GPU_Max_Clock`**: Membaca batas clock maksimum GPU.
22. **`#12 Get_GPU_Boost_Clock`**: Membaca spesifikasi Boost Clock GPU.
23. **`#13 Get_GPU_Base_Clock`**: Membaca spesifikasi Base Clock GPU.
24. **`#14 Get_GPU_ALLInfo`**: Mengambil rangkuman data clock/status GPU sekaligus.
25. **`#16 Get_GPU_Temp`**: Membaca suhu core GPU saat ini dalam derajat Celcius.
26. **`#32 CheckGPU_Thermal`**: Memeriksa status sensor dan kebijakan termal GPU (`NvAPI_GPU_ClientThermalPoliciesGetStatus`).
27. **`#33 Get_GPU_defaultMaxTemp`**: Membaca batas suhu maksimum bawaan pabrik GPU.
28. **`#46 Get_GPU_Util`**: Membaca persentase penggunaan (utilization `%`) GPU core.
29. **`#47 Check_GPU_VRAM_Clock`**: Memeriksa status pembacaan clock memori VRAM.
30. **`#27 Get_GPU_Memory_boost`**: Membaca spesifikasi frekuensi boost VRAM.
31. **`#29 Get_GPU_Memory_base`**: Membaca spesifikasi frekuensi dasar VRAM.

**Batas Rentang Overclock & Kurva V/F:**
32. **`#17 Get_GPU_Overclock_range`**: Mengambil rentang offset overclock core GPU yang diizinkan VBIOS.
33. **`#22 Get_GPU_Overclock_Max`**: Mengambil batas maksimum offset overclock core GPU.
34. **`#30 Get_GPU_Overclock_rangeMax`**: Mengambil nilai batas atas rentang overclock core GPU.
35. **`#34 Get_GPU_Overclock_rangeMin`**: Mengambil nilai batas bawah (underclock) core GPU.
36. **`#18 Get_Memory_range`**: Mengambil rentang offset overclock VRAM.
37. **`#26 Get_Memory_range_max`**: Mengambil batas atas rentang frekuensi memori.
38. **`#31 Get_Memory_OC_max`**: Mengambil nilai maksimum overclock VRAM.
39. **`#38 Get_Memory_range_min`**: Mengambil batas bawah rentang frekuensi memori.
40. **`#19 Get_Volt_range`**: Mengambil rentang voltase GPU yang tersedia.
41. **`#23 run_ReadOCinfo`**: Memuat dan memperbarui seluruh struktur informasi kapabilitas OC dari driver.
42. **`#35 Get_VFPointFile`**: Membaca titik-titik kurva Voltage-Frequency (`ClkVfPoints`) GPU.

**Pengaturan Overclock, Lock Clock, & Thermal Limit:**
43. **`#37 Set_VFOffset`**: Mengatur offset pada titik kurva Voltage-Frequency (`NvAPI_GPU_ClockClientClkVfPointsSetControl`).
44. **`#39 Set_CoreOC`**: Mengatur offset overclock Core GPU dalam MHz (`NvAPI_GPU_SetPstates20`).
45. **`#40 Set_MEMOC`**: Mengatur offset overclock VRAM/Memory GPU dalam MHz.
46. **`#41 Set_ManualMode`**: Mengaktifkan mode tuning manual GPU.
47. **`#42 Set_LinearMode`**: Mengatur mode kurva frekuensi linier.
48. **`#43 Lock_Pstate`**: Mengunci GPU pada P-state tertentu.
49. **`#44 Lock_Frequency`**: Mengunci frekuensi core GPU pada angka MHz tertentu.
50. **`#45 Lock_Frequency_MEM`**: Mengunci frekuensi memori VRAM pada angka MHz tertentu.
51. **`#51 SetThermalLimit`**: Mengatur batas suhu throttle (Thermal Target Limit) GPU.

---

### 7. `PCFapi.dll` (1 Fungsi — ABI: `extern "system"`)
Digunakan oleh `ControlGPU.exe` saat mengganti profil daya untuk memperbarui tabel **NVIDIA Platform Controller Framework (Dynamic Boost)** antara CPU dan GPU.

Daftar seluruh fungsi:
1. **`#1 Set_BSOC_Table`** (`(table_bytes: *const u8) -> ()`): Mengirimkan array konfigurasi tabel daya BSOC/PCF ke driver Dynamic Boost.

---

### 8. `powerlife.dll` (71 Fungsi — ABI: `extern "system"`)
Library manajemen skema daya Windows (Power Plan), aksi tombol power/sleep/tutup layar (lid), kecerahan AC/DC, batas baterai kritis, serta penghematan daya PCIe ASPM. `CC40.exe` memanggil `#43` dan `#57` berdasarkan nomor ordinal, sedangkan `FnKey.exe` memanggil puluhan fungsi lainnya.

Daftar seluruh 71 fungsi (urut berdasarkan kategori):

**Manajemen Power Plan (Skema Daya):**
1. **`#3 CreatePowerPlan`**: Membuat Power Plan kustom Clevo baru di Windows.
2. **`#4 DeletePowerPlan`**: Menghapus Power Plan kustom berdasarkan indeks/ID.
3. **`#54 DeletePowerPlan_Performance`**: Menghapus profil Power Plan Performance kustom.
4. **`#21 GetActivePowerPlan`**: Mengambil kode profil Power Plan yang sedang aktif.
5. **`#22 SetActivePowerPlan`**: Mengaktifkan Power Plan berdasarkan kode profil.
6. **`#43 GetActivePowerPlanGUID`** (`() -> Guid`): Mengambil `GUID` skema daya Windows yang sedang aktif (dipanggil langsung oleh `CC40.exe`).
7. **`#44 SetActivePowerPlanGUID`**: Mengaktifkan skema daya Windows menggunakan `GUID`.
8. **`#38 ReloadActivePowerPlan`**: Memuat ulang (refresh) pengaturan skema daya aktif agar langsung diterapkan OS.
9. **`#25 GetNtPowerInformation`**: Membungkus panggilan `CallNtPowerInformation` untuk info kapabilitas daya sistem.

**Kecerahan Layar & Timeout Layar/Disk/Sleep/Hibernate (AC vs DC/Baterai):**
10. **`#36 SetACBrightness`**: Mengatur persentase kecerahan layar saat colok charger (AC).
11. **`#37 GetACBrightness`**: Membaca target kecerahan layar pada mode AC.
12. **`#39 SetDCBrightness`**: Mengatur persentase kecerahan layar saat memakai baterai (DC).
13. **`#40 GetDCBrightness`**: Membaca target kecerahan layar pada mode DC.
14. **`#5 GetVideoTimeoutDC`**: Membaca waktu tunggu layar mati otomatis saat mode baterai (detik).
15. **`#6 GetVideoTimeoutAC`**: Membaca waktu tunggu layar mati otomatis saat colok AC.
16. **`#7 SetVideoTimeoutAC`**: Mengatur waktu tunggu layar mati otomatis saat colok AC.
17. **`#8 SetVideoTimeoutDC`**: Mengatur waktu tunggu layar mati otomatis saat mode baterai.
18. **`#47 GetVideoDimDC`**: Membaca waktu tunggu peredupan layar (dim) saat baterai.
19. **`#48 GetVideoDimAC`**: Membaca waktu tunggu peredupan layar saat AC.
20. **`#49 SetVideoDimAC`**: Mengatur waktu tunggu peredupan layar saat AC.
21. **`#50 SetVideoDimDC`**: Mengatur waktu tunggu peredupan layar saat baterai.
22. **`#9 GetHDDTimeoutAC`**: Membaca timeout mematikan harddisk pada mode AC.
23. **`#10 GetHDDTimeoutDC`**: Membaca timeout mematikan harddisk pada mode baterai.
24. **`#11 SetHDDTimeoutAC`**: Mengatur timeout mematikan harddisk pada mode AC.
25. **`#12 SetHDDTimeoutDC`**: Mengatur timeout mematikan harddisk pada mode baterai.
26. **`#13 GetSleepTimeoutAC`**: Membaca waktu masuk Sleep otomatis saat AC.
27. **`#14 GetSleepTimeoutDC`**: Membaca waktu masuk Sleep otomatis saat baterai.
28. **`#15 SetSleepTimeoutAC`**: Mengatur waktu masuk Sleep otomatis saat AC.
29. **`#16 SetSleepTimeoutDC`**: Mengatur waktu masuk Sleep otomatis saat baterai.
30. **`#17 GetHibernateTimeoutAC`**: Membaca waktu masuk Hibernate otomatis saat AC.
31. **`#18 GetHibernateTimeoutDC`**: Membaca waktu masuk Hibernate otomatis saat baterai.
32. **`#19 SetHibernateTimeoutAC`**: Mengatur waktu masuk Hibernate otomatis saat AC.
33. **`#20 SetHibernateTimeoutDC`**: Mengatur waktu masuk Hibernate otomatis saat baterai.
34. **`#26 DisableHybirdSleep`**: Mematikan fitur Hybrid Sleep Windows.
35. **`#51 EnableHybirdSleep`**: Mengaktifkan fitur Hybrid Sleep Windows.
36. **`#42 SetAllowWakeTimes`**: Mengatur izin Wake Timers pada Power Plan.
37. **`#73 SetModernStandbyConnectivityInStandby`**: Mengatur koneksi jaringan saat laptop berada dalam mode Modern Standby (S0 Low Power Idle).

**Aksi Tombol Fisik (Power Button, Sleep Button, & Tutup Layar / Lid):**
38. **`#29 GetLIDACTIONAC`**: Membaca aksi saat layar ditutup ketika colok AC (Do Nothing / Sleep / Hibernate / Shut Down).
39. **`#30 GetLIDACTIONDC`**: Membaca aksi saat layar ditutup ketika memakai baterai.
40. **`#59 SetLIDACTIONAC`**: Mengatur aksi saat layar ditutup ketika colok AC.
41. **`#60 SetLIDACTIONDC`**: Mengatur aksi saat layar ditutup ketika memakai baterai.
42. **`#32 GetPBUTTONACTIONAC`**: Membaca aksi tombol Power pada mode AC.
43. **`#33 GetPBUTTONACTIONDC`**: Membaca aksi tombol Power pada mode baterai.
44. **`#52 SetPBUTTONACTION`**: Mengatur aksi tombol Power.
45. **`#34 GetSBUTTONACTIONAC`**: Membaca aksi tombol Sleep pada mode AC.
46. **`#35 GetSBUTTONACTIONDC`**: Membaca aksi tombol Sleep pada mode baterai.
47. **`#31 MySystemShutDown`**: Memicu prosedur shutdown/sleep sistem dengan hak akses privilege Windows.

**Batas Baterai & Mode Utilitas Baterai:**
48. **`#57 BatteryUtilityModeExist`** (`() -> bool`): Mengecek apakah sistem mendukung Battery Utility / FlexiCharger (dipanggil langsung oleh `CC40.exe`).
49. **`#55 GetDCCriticalBatteryLevel`**: Membaca persentase batas baterai kritis.
50. **`#56 GetDCCriticalBatteryAction`**: Membaca aksi saat baterai menyentuh batas kritis.
51. **`#61 SetLowBatteryLevel`**: Mengatur persentase peringatan baterai lemah (Low Battery).
52. **`#62 SetCriticalBatteryLevel`**: Mengatur persentase batas baterai kritis.
53. **`#63 SetReservelBatteryLevel`**: Mengatur persentase cadangan baterai (Reserve Battery).
54. **`#64 SetACCriticalBatteryDoNothing`**: Mencegah laptop mati mendadak karena level baterai kritis ketika charger AC baru saja dicolokkan.
55. **`#66 SetCriticalBatteryAction`**: Mengatur aksi saat baterai kritis pada Power Plan aktif.
56. **`#67 SetCriticalBatteryActionWithGuid`**: Mengatur aksi baterai kritis pada Power Plan dengan GUID tertentu.
57. **`#68 GetDCLowBatteryLevel`**: Membaca persentase batas baterai lemah pada mode DC.
58. **`#69 GetDCCriticalBatteryNotification`**: Membaca status notifikasi baterai kritis.
59. **`#70 GetDCLowBatteryNotification`**: Membaca status notifikasi baterai lemah.
60. **`#71 GetDCLowBatteryAction`**: Membaca aksi saat baterai lemah (DC).
61. **`#72 GetDCReserveBatteryLevel`**: Membaca persentase level Reserve Battery saat ini.

**Throttle CPU, PCIe ASPM, USB, & I/O Hardware Khusus:**
62. **`#27 SetPROCESSOR_PROCTHROTTLE`**: Mengatur batas maksimum state prosesor (`PROCTHROTTLEMAX` `%`) di Power Plan.
63. **`#28 SetPROCESSOR_PROCTHROTTLE_Default`**: Mengembalikan batas state prosesor ke nilai bawaan (100%).
64. **`#41 SetUSB`**: Mengatur fitur USB Selective Suspend pada skema daya.
65. **`#46 UMAModeExist`**: Mengecek apakah sistem berjalan pada mode iGPU saja (UMA / MSHybrid dGPU off).
66. **`#58 Set_ASPM`**: Mengatur kebijakan penghematan daya PCI Express Active State Power Management (ASPM).
67. **`#65 Set_ASPMEx`**: Mengatur kebijakan PCIe ASPM untuk skema/kondisi spesifik.
68. **`#53 P270_ASPM_Fix`**: Workaround khusus kompatibilitas PCIe ASPM untuk board seri P270.
69. **`#45 x72Special`**: Penyesuaian profil daya khusus untuk board seri P7xx/x72.
70. **`#23 WritePort`**: Operasi tulis port I/O tingkat rendah (legacy).
71. **`#24 ReadPort`**: Operasi baca port I/O tingkat rendah (legacy).

---

### 9. `HID_Device.dll` (3 Fungsi — ABI: `extern "C"` / `cdecl`)
Pembungkus komunikasi USB HID generik menggunakan `setupapi.dll` dan `hid.dll`. Dipakai oleh `CC40.exe`, `KBLED.dll`, dan `perkeyhook.exe` untuk mengirim feature report ke mikrokontroler LED USB eksternal/internal.

Signature FFI Rust:
```rust
unsafe extern "C" {
    fn Init_HIDdevice(vid: i32, pid: i32, usage_page: i32, usage: i32) -> bool;
    fn WriteData(b0: u8, b1: u8, b2: u8, buf: *const u8) -> i32;
    fn ReadData(b0: u8, b1: u8, out_buf: *mut u8, len: u8) -> i32;
}
```

Daftar seluruh fungsi:
1. **`#1 Init_HIDdevice`**: Mencari dan membuka handle perangkat USB HID yang cocok dengan `VID`, `PID`, `UsagePage`, dan `Usage`.
2. **`#2 WriteData`**: Mengirimkan paket kontrol/data HID ke perangkat yang sudah diinisialisasi.
3. **`#3 ReadData`**: Membaca respons paket byte dari perangkat USB HID.

---

### 10. `perkey_api.dll` (4 Fungsi — ABI: `extern "C"` / `cdecl`)
Khusus untuk sasis Clevo yang memakai chip pengontrol lampu keyboard **Per-Key RGB ITE 8910** (`VID_048D&PID_8910`).

Signature FFI Rust:
```rust
unsafe extern "C" {
    fn InitPerkeyIo() -> isize;
    fn SetLEDStatus(b0: u8, b1: u8, r: u8, g: u8, b: u8);
    fn GetLedData(b0: u8, b1: u8, out_buf: *mut u8, len: u8) -> i32;
    fn SetLEDStatusAll(buf: *const u8) -> i32; // untuk update matriks penuh
}
```

Daftar seluruh fungsi:
1. **`#1 InitPerkeyIo`**: Membuka koneksi HID ke kontroler keyboard ITE 8910.
2. **`#2 SetLEDStatus`**: Mengatur warna RGB atau efek pada indeks tombol/parameter tertentu.
3. **`#3 GetLedData`**: Membaca konfigurasi warna/status dari kontroler keyboard.
4. **`#4 SetLEDStatusAll`**: Mengirimkan pembaruan warna untuk seluruh matriks tombol sekaligus.

---

### 11. `LineLEDAPI.dll` (6 Fungsi Bernama — ABI: `extern "C"` / `cdecl`)
Khusus untuk sasis Clevo yang memiliki lampu **Lightbar RGB depan/tepi** berbasis chip **ITE 8297** (`VID_048D&PID_8297`).

Daftar seluruh fungsi:
1. **`#1 InitLineLEDIo`** (`() -> bool`): Membuka koneksi HID ke kontroler lightbar ITE 8297.
2. **`#2 SetLEDStatus`**: Mengatur warna/status dasar LED lightbar.
3. **`#3 GetLedData`**: Membaca data status lightbar saat ini.
4. **`#5 GetInfo`**: Mengambil informasi firmware/kapabilitas kontroler lightbar.
5. **`#6 SetLEDMode`**: Mengubah mode animasi lightbar (statis, napas/breathe, wave, mati, dll.).
6. **`#7 SetLightBarData62`** (`(cmd: u8, data62: *const u8) -> i32`): Mengirimkan paket data warna 62-byte ke rangkaian LED lightbar.

---

### 12. `kb.dll` (20 Fungsi — ABI: `extern "system"`)
API utama fitur **FlexiKey** (tab ikon ketiga di Control Center) yang menangani pembuatan makro tombol keyboard, makro tombol mouse, teks ekspres (string macro), serta penghitung statistik penekanan tombol. `kb.dll` wajib berdampingan dengan `HKFltrLib.dll`.

Daftar seluruh 20 fungsi:
1. **`#1 EnableFilter`**: Mengaktifkan intersepsi makro pada keyboard.
2. **`#2 DisableFilter`**: Menonaktifkan intersepsi makro pada keyboard.
3. **`#3 ClearFilterMacro`**: Menghapus semua makro keyboard yang sedang aktif di filter driver.
4. **`#4 CreateMacroKey`**: Mendaftarkan makro urutan penekanan tombol beserta jeda waktu pada satu tombol keyboard.
5. **`#19 CreateMacroKeyEx`**: Versi perluasan pendaftaran makro tombol keyboard (mendukung mode repeat/opsi tambahan).
6. **`#5 RemoveMacroKey`**: Menghapus makro dari satu tombol keyboard tertentu.
7. **`#6 CreateStringKey`**: Mendaftarkan fitur Express Text (satu tombol otomatis mengetikkan kalimat tertentu).
8. **`#7 CreateFilterSysEvent`**: Mengikat tombol keyboard ke aksi sistem (misalnya Launch App atau fungsi khusus).
9. **`#12 EnableFilter_Mouse`**: Mengaktifkan intersepsi makro pada tombol mouse.
10. **`#13 DisableFilter_Mouse`**: Menonaktifkan intersepsi makro pada tombol mouse.
11. **`#14 ClearFilterMacro_Mouse`**: Menghapus seluruh daftar makro mouse aktif.
12. **`#8 CreateMacroKey_Mouse`**: Mendaftarkan makro urutan aksi pada tombol mouse.
13. **`#20 CreateMacroKey_MouseEx`**: Versi perluasan pendaftaran makro tombol mouse.
14. **`#10 RemoveMacroKey_Mouse`**: Menghapus makro dari tombol mouse tertentu.
15. **`#9 CreateStringKey_Mouse`**: Mendaftarkan Express Text pada tombol mouse.
16. **`#11 CreateFilterSysEvent_Mouse`**: Mengikat tombol mouse ke event/aksi sistem.
17. **`#15 StartFilterLog`**: Memulai pencatatan statistik frekuensi penekanan tombol (heatmap statistik FlexiKey).
18. **`#16 StopFilterLog`**: Menghentikan pencatatan statistik penekanan tombol.
19. **`#17 CountFilterLog`**: Membaca jumlah entri catatan statistik tombol yang terkumpul.
20. **`#18 GetFilterLog`**: Mengambil data hitungan statistik penekanan tiap tombol dari driver.

---

### 13. `HKFltrLib.dll` (25 Fungsi — Buatan Insyde Software Corp.)
Library tingkat rendah (*HotKey Filter Control Library*) yang dipakai di balik layar oleh `kb.dll` untuk mengirim IOCTL langsung ke driver filter keyboard/mouse (`CHKFltrDev`). Kamu jarang perlu memanggil DLL ini secara manual jika sudah memakai `kb.dll`, namun file ini **wajib ada di folder yang sama** apabila `kb.dll` dimuat.

Daftar seluruh 25 fungsi:
1. **`#17 HKFltrLib_OpenDevice`**: Membuka koneksi handle ke driver filter hotkey Insyde.
2. **`#8 HKFltrLib_CloseDevice`**: Menutup handle driver filter hotkey.
3. **`#14 HKFltrLib_GetError`**: Mengambil kode error terakhir dari operasi filter driver.
4. **`#12 HKFltrLib_EnableFilter`**: Mengaktifkan atau menonaktifkan penyaringan input pada driver.
5. **`#13 HKFltrLib_EnableUsbDevice`**: Mengaktifkan dukungan filter makro untuk keyboard/mouse USB eksternal.
6. **`#10 HKFltrLib_CreateKeyCollection`**: Membuat objek koleksi rangkaian makro di memori.
7. **`#11 HKFltrLib_DeleteKeyCollection`**: Menghapus objek koleksi rangkaian makro.
8. **`#7 HKFltrLib_ClearKeyCollection`**: Mengosongkan isi koleksi rangkaian makro.
9. **`#2 HKFltrLib_AddKeyCode`**: Menambahkan kode tombol tunggal ke koleksi makro.
10. **`#19 HKFltrLib_RemoveKeyCode`**: Menghapus kode tombol dari koleksi makro.
11. **`#3 HKFltrLib_AddKeyString`**: Menambahkan rangkaian karakter teks ke koleksi makro.
12. **`#20 HKFltrLib_RemoveKeyString`**: Menghapus rangkaian teks dari koleksi makro.
13. **`#4 HKFltrLib_AddMacroDown`**: Menambahkan event tombol ditekan (*key down*) beserta timestamp delay.
14. **`#5 HKFltrLib_AddMacroUp`**: Menambahkan event tombol dilepas (*key up*) beserta timestamp delay.
15. **`#1 HKFltrLib_AddFilterMacro`**: Memasang koleksi makro yang sudah dirakit ke driver untuk tombol pemicu tertentu.
16. **`#18 HKFltrLib_RemoveFilterMacro`**: Mencabut makro tombol pemicu tertentu dari driver.
17. **`#6 HKFltrLib_ClearFilterMacro`**: Menghapus semua makro yang terpasang di driver.
18. **`#16 HKFltrLib_ImmediateMacro`**: Menjalankan eksekusi makro seketika saat itu juga.
19. **`#21 HKFltrLib_SimulateDown`**: Menyuntikkan simulasi penekanan tombol ke input sistem lewat driver.
20. **`#22 HKFltrLib_SimulateUp`**: Menyuntikkan simulasi pelepasan tombol ke input sistem lewat driver.
21. **`#23 HKFltrLib_StartFilterLog`**: Memulai perekaman statistik tombol pada level driver.
22. **`#24 HKFltrLib_StopFilterLog`**: Menghentikan perekaman statistik tombol pada level driver.
23. **`#25 HKFltrLib_UpdateFilterLog`**: Menyegarkan buffer statistik tombol dari kernel driver ke user-mode.
24. **`#9 HKFltrLib_CountFilterLog`**: Mengambil jumlah item statistik yang tercatat.
25. **`#15 HKFltrLib_GetFilterLog`**: Membaca entri data statistik penekanan tombol.

---

### 14–16. `msvcp140.dll`, `vcruntime140.dll`, `vcruntime140_1.dll`
Ketiganya adalah library runtime standar Microsoft Visual C++ (`x64`). Disertakan di dalam `dlls/` supaya `GetCurrentCpuSpeed.dll` dan DLL C++ lainnya tetap bisa dimuat lewat `libloading` dengan mulus meskipun dijalankan di Windows bersih yang belum terpasang redistributable VC++ 2015–2022.
