#!/usr/bin/env bash
# Instalace závislostí pro Hardware Monitor na Linux Mint / Ubuntu / Debian
set -euo pipefail

echo "=== Instalace systémových závislostí ==="
sudo apt-get update -qq
sudo apt-get install -y -qq \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libglib2.0-dev \
  libpcre2-dev \
  libffi-dev \
  libmount-dev \
  libselinux1-dev \
  libsysprof-capture-4-dev \
  zlib1g-dev \
  pkg-config

echo ""
echo "=== Instalace Rustu ==="
if ! command -v rustc &>/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  . "$HOME/.cargo/env"
fi

echo ""
echo "=== Instalace Node.js ==="
if ! command -v node &>/dev/null; then
  curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
  sudo apt-get install -y nodejs
fi

echo ""
echo "=== Instalace npm závislostí ==="
cd "$(dirname "$0")"
npm install

echo ""
echo "=== Hotovo ==="
echo "Spuštění: npm run tauri dev"
