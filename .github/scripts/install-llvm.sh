#!/usr/bin/env bash

set -euo pipefail

# Ubuntu 24.04's default repositories do not provide the required LLVM major.
key="$RUNNER_TEMP/llvm.asc"
keyring=/etc/apt/keyrings/llvm.asc
checksum=8b2a587ffd672c4687e7581dad4b2f6c1bb2ad6b480cd9771ba2ff48e0b8c75d

curl --fail --silent --show-error --location https://apt.llvm.org/llvm-snapshot.gpg.key --output "$key"
echo "$checksum  $key" | sha256sum --check
sudo install -D -m 0644 "$key" "$keyring"

echo "deb [signed-by=$keyring] https://apt.llvm.org/noble/ llvm-toolchain-noble-23 main" \
  | sudo tee /etc/apt/sources.list.d/llvm-23.list
sudo apt-get update
sudo apt-get install --yes --no-install-recommends clang-23 llvm-23-dev

config="$LLVM_SYS_231_PREFIX/bin/llvm-config"
version="$("$config" --version)"
[[ "$version" == 23.1.* ]]
"$config" --link-shared --libs core

echo "LLVM version: $version"
cache_prefix="$RUNNER_OS-$RUNNER_ARCH-ubuntu24.04-rust$RUST_TOOLCHAIN-llvm$version-$CACHE_HASH"
echo "cache-prefix=$cache_prefix" >> "$GITHUB_OUTPUT"
echo "$LLVM_SYS_231_PREFIX/bin" >> "$GITHUB_PATH"
