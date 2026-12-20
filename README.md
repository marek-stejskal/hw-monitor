# HW Monitor

Cross-platform desktop aplikace pro sledování hardwarových metrik.

Podrobnosti v [tauri-app/README.md](tauri-app/README.md).

## Struktura

```
hw-monitor/
├── tauri-app/          ← Tauri 2 aplikace (Rust + React)
│   ├── src/            ← React frontend (TypeScript)
│   ├── src-tauri/      ← Rust backend
│   ├── .github/        ← GitHub Actions CI
│   ├── setup-linux-mint.sh
│   └── README.md
└── README.md
```

## Rychlý start

```bash
cd tauri-app
bash setup-linux-mint.sh   # Linux Mint / Ubuntu / Debian
npm run tauri dev           # spuštění
```