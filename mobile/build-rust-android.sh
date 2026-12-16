#!/usr/bin/env sh
# Cross-compiles the Rust core for Android and drops the .so where Gradle
# packages it. Requires: Android NDK, cargo-ndk, rustup Android targets.
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   export ANDROID_NDK_HOME=/path/to/ndk
set -eu

: "${ANDROID_NDK_HOME:?defina ANDROID_NDK_HOME para o NDK instalado}"

cd "$(dirname "$0")/.."

cargo ndk \
  -t arm64-v8a \
  -t armeabi-v7a \
  -t x86_64 \
  -o mobile/app/android/app/src/main/jniLibs \
  build -p rustsound-mobile --release

find mobile/app/android/app/src/main/jniLibs -name 'librustsound_mobile.so' -print
