#!/bin/bash
set -eu
cd "$(dirname "$0")"/..
test "$(uname -sm)" = 'Darwin arm64'
mkdir -p build
toolchain(){
  v=0.0.$1
  dir=build/lang$2
  if ! test -x "$dir/blood"; then
    mkdir -p "$dir"
    curl -fsSL "https://github.com/anomalyco/blood/releases/download/v$v/blood-$v-macos-arm64.tar.gz" -o "build/$1.tgz"
    echo "$3  build/$1.tgz" | shasum -a 256 -c -
    tar xzf "build/$1.tgz" -C "$dir"
  fi
  "$dir/blood" --version
}
toolchain 20 20 37dc883a2d77a5331526331da3afc10ed796ebaae739c5d676e05614f3cd4d92
toolchain 21 '' 6e9ab48ee402bbec2d22ac5fcf414ab01d2fe5faec5a52c6204df1d299245f5a
toolchain 25 25 d480f13c805a11a829297fd5dcc9cb0cef71fbcbbacae87725dd3edaabdbe566
