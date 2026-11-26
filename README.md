# waMic

Phone as a PC microphone. Rust on Windows 10, tiny Kotlin app on Android.

## Why it is light and fast
- The window is drawn on the CPU (no OpenGL), so RAM stays low and an idle window uses 0% CPU.
- 48 kHz mono 16-bit PCM, no codec, so no encode/decode delay.
- Phone sends 10 ms frames. Wi-Fi uses UDP, USB uses TCP (no-delay) through `adb reverse`.
- PC plays through WASAPI with ~5 ms device buffers and a ~20 ms jitter buffer.
  If the buffer grows past 60 ms it drops old audio, so delay never builds up.

## Build the PC app
Install Rust (https://rustup.rs) and Visual Studio Build Tools (Desktop development with C++), then:

    cargo build --release

The exe is `target\release\wamic.exe`.

## Build the phone app
Open the `android` folder in Android Studio, then Build > Build APK.

## Use it
1. Install VB-CABLE (free virtual audio cable). Windows has no built-in virtual mic.
2. Start waMic. It picks "CABLE Input" automatically.
3. In Discord, OBS, games and so on, choose **CABLE Output** as your microphone.
4. Wi-Fi: type the address shown in waMic into the phone app (same network).
5. USB: turn on USB debugging, plug in, run the command shown in waMic once per plug-in, enter 127.0.0.1 on the phone.
6. Allow waMic through Windows Firewall on first start (Wi-Fi mode).
