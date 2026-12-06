# ChargeWatch

Aplikasi Android berbasis Rust untuk memantau persentase dan status baterai
saat bermain game. Aplikasi membaca informasi yang diekspos perangkat di
`/sys/class/power_supply`; sebagian perangkat Android membatasi akses ini,
sehingga data baterai mungkin tidak tersedia.

ChargeWatch tidak dapat memaksa baterai tetap bertambah, mengubah arus
pengisian, atau mengaktifkan bypass charging. Hasil pengisian bergantung pada
charger, kabel, beban game, suhu, dan dukungan perangkat. Jika baterai tetap
berkurang, gunakan charger yang sesuai dan kurangi beban game.

## Unduh APK Debug

APK Android ARM64 tersedia di [GitHub Releases](https://github.com/Strt1/Krrnl/releases/latest/download/ChargeWatch-debug.apk).

## Build

Dengan Rust, Android SDK, Android NDK, dan target Rust `aarch64-linux-android`
terpasang:

```sh
cargo install cargo-apk
rustup target add aarch64-linux-android
cargo apk build
```

`cargo apk build` membuat APK debug. Tes logika lokal:

```sh
cargo test
```