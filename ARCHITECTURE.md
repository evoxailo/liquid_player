# LiquidPlayer — Architecture Reference

> Версия: 0.1 | Дата: декабрь 2026 | Статус: Проектирование

---

## Концепция

LiquidPlayer — локальный аудиоплеер для Android с визуальным эффектом Liquid Glass
(GPU-размытие, преломление, блики реагирующие на суббас).
Rust — ядро (аудио, DSP, БД, сеть), Kotlin/Compose — UI и Android SDK.

---

## Стек

| Слой | Технология |
|---|---|
| Аудио-вывод | Rust + `oboe` 0.6 (Android AAudio/OpenSL ES) |
| Декодирование | `symphonia` 0.5 (FLAC, MP3, OGG, WAV, Opus) |
| DSP / FFT | `rustfft` 6.2, `biquad` 0.4, `rubato` 0.15 |
| Анализ треков | `ort` 2.0 (ONNX), `ndarray` 0.16, BPM: custom |
| MP3 кодирование | `lame` bindings 0.1 |
| Теги | `id3` 1.14, `metaflac` 0.2, `mp4ameta` 0.13 |
| База данных | `rusqlite` 0.32 (bundled), `sea-query` 0.32 |
| Нечёткий поиск | `nucleo` 0.5, `strsim` 0.11 |
| HTTP-сервер | `axum` 0.8, `tokio` 1.42 |
| Сеть / OAuth | `reqwest` 0.12, `oauth2` 5.0 |
| Скрипты плагинов | `rhai` 1.19 (основа), `mlua` 0.10 (опционально) |
| FFI → Kotlin | `uniffi` 0.28, `jni` 0.21 (hot-path) |
| UI | Kotlin + Jetpack Compose |
| Liquid Glass | Android AGSL + `RenderEffect` (API 31+) |
| Авторизация | Google Credential Manager + OAuth 2.0 PKCE |
| Бэкап | Google Drive AppData Folder |

---

## Структура репозитория

```
liquid_player/
├── core/                        # Rust-ядро
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs               # UniFFI entry point
│   │   ├── audio/
│   │   │   ├── engine.rs        # oboe callback, ring buffer
│   │   │   ├── decoder.rs       # symphonia wrapper
│   │   │   ├── crossfade.rs     # BPM-aware crossfade (rubato)
│   │   │   └── gapless.rs       # двойной буфер декодирования
│   │   ├── dsp/
│   │   │   ├── pipeline.rs      # DSP конвейер
│   │   │   ├── eq.rs            # параметрический EQ (biquad)
│   │   │   ├── crossfeed.rs     # кроссфид для наушников
│   │   │   ├── vocal_remover.rs # подавление центрального канала
│   │   │   └── fft.rs           # FFT анализатор (rustfft)
│   │   ├── library/
│   │   │   ├── scanner.rs       # сканирование файловой системы
│   │   │   ├── dedup.rs         # дедупликация по качеству
│   │   │   ├── analysis.rs      # фоновый анализ BPM/energy/embedding
│   │   │   └── wave.rs          # «Бесконечная волна» (похожие треки)
│   │   ├── db/
│   │   │   ├── schema.rs        # SQLite схема (миграции)
│   │   │   ├── tracks.rs        # CRUD для треков и файлов
│   │   │   ├── playlists.rs     # CRUD для плейлистов
│   │   │   ├── dsp_profiles.rs  # профили EQ/AutoEQ
│   │   │   └── downloads.rs     # очередь загрузок
│   │   ├── sources/
│   │   │   ├── provider.rs      # трейт AudioSourceProvider
│   │   │   ├── manifest.rs      # JSON-манифест плагина
│   │   │   ├── scripting.rs     # Rhai sandbox
│   │   │   └── downloader.rs    # менеджер загрузок + ID3 тег
│   │   ├── server/
│   │   │   ├── http.rs          # axum HTTP-сервер (Wi-Fi Transfer)
│   │   │   └── routes.rs        # маршруты: upload, browse, stream
│   │   ├── autoeq/
│   │   │   ├── db.rs            # офлайн-база AutoEQ профилей
│   │   │   └── apply.rs         # применение коррекции АЧХ
│   │   ├── backup/
│   │   │   ├── export.rs        # сериализация в файл
│   │   │   └── drive.rs         # Google Drive AppData sync
│   │   └── ffi.rs               # UniFFI интерфейс (публичный API)
├── android/                     # Android-проект
│   ├── app/
│   │   ├── src/main/
│   │   │   ├── kotlin/
│   │   │   │   ├── service/
│   │   │   │   │   └── PlayerService.kt    # ForegroundService + MediaSession
│   │   │   │   ├── ui/
│   │   │   │   │   ├── screens/            # Compose экраны
│   │   │   │   │   ├── components/
│   │   │   │   │   │   ├── LiquidGlassCard.kt
│   │   │   │   │   │   └── SpectrumVisualizer.kt
│   │   │   │   │   └── shaders/
│   │   │   │   │       └── liquid_glass.agsl
│   │   │   │   ├── auth/
│   │   │   │   │   └── GoogleAuthManager.kt
│   │   │   │   └── MainViewModel.kt
│   │   │   └── res/
│   ├── build.gradle.kts
│   └── CMakeLists.txt           # сборка Rust → .so
├── ARCHITECTURE.md
├── Cargo.toml                   # workspace root
└── README.md
```

---

## Потоки данных

### Аудио (realtime-изолированный)

```
symphonia decoder  →  gapless double-buffer  →  DSP pipeline
                                                      │
                              ┌───────────────────────┤
                              │                       │
                         oboe callback           FFT frame
                         (audio thread)          (AtomicRingBuffer)
                              │                       │
                         AAudio HAL             Kotlin polling
                                                 (16ms / 60fps)
                                                      │
                                               AGSL shader uniforms
```

### Liquid Glass Pipeline

```
FFT frame (1024 samples)
  → суббас энергия (20–80 Hz)   → blur radius (8–24dp)
  → мид энергия (80–2000 Hz)    → refraction distortion
  → Palette API (обложка)       → tint color
  → все данные → AGSL uniforms  → GPU рендер
```

### Провайдер загрузок (Plugin System)

```
JSON манифест
  → SourceManager.load()
  → Rhai скрипт (sandbox)
  → AudioSourceProvider трейт
       ├── search(query) → Vec<SearchResult>
       ├── get_stream_url(id) → String
       └── get_metadata(id) → TrackMeta

DownloadManager:
  SQLite (downloads table) → очередь
  → reqwest stream → tempfile
  → lame encode → MP3
  → id3 write tags + cover
  → move to /Music/LiquidPlayer/
  → library scanner → БД
```

---

## Схема UniFFI (публичный Rust API → Kotlin)

```rust
// core/src/ffi.rs — упрощённая схема
uniffi::include_scaffolding!("liquid_player");

// Воспроизведение
fn play_track(track_id: String) -> Result<()>;
fn pause() -> Result<()>;
fn seek_ms(position: u64) -> Result<()>;
fn set_volume(vol: f32) -> Result<()>;

// FFT (polling)
fn get_fft_frame() -> FftFrame;  // lock-free read

// Библиотека
fn scan_library(root_path: String) -> Result<u32>;
fn search_local(query: String) -> Vec<TrackInfo>;
fn get_track(id: String) -> Option<TrackInfo>;

// DSP
fn apply_eq_profile(profile_id: String) -> Result<()>;
fn set_crossfeed(amount: f32) -> Result<()>;

// Загрузки
fn start_download(source_id: String, item_id: String) -> Result<String>;
fn get_download_progress(id: String) -> DownloadProgress;

// Wi-Fi сервер
fn start_wifi_server(port: u16) -> Result<String>;  // → URL
fn stop_wifi_server() -> Result<()>;

// Бэкап
fn export_backup(path: String) -> Result<()>;
```

---

## Правила работы с потоками

| Поток | Что делает | Запреты |
|---|---|---|
| `oboe` audio callback | Вывод семплов | Аллокации, I/O, mutex блокировки |
| `tokio` runtime | Сеть, БД, загрузки, сервер | — |
| `rayon` thread pool | Анализ BPM/FFT/эмбеддинг | — |
| Android Main Thread | Compose UI, MediaSession | Нет тяжёлых вычислений |

**FFT bridge:** `AtomicRingBuffer` с 3 слотами. Аудио-поток пишет, Kotlin читает без блокировки.

---

## Roadmap

| Этап | Описание |
|---|---|
| 1 — MVP Audio | symphonia + oboe + scan /Music |
| 2 — Kotlin Shell | UniFFI + Compose список + MediaSession |
| 3 — DSP Baseline | EQ + crossfeed + FFT ring buffer |
| 4 — Liquid Glass | AGSL шейдер + FFT uniforms + Palette |
| 5 — Gapless/Crossfade | Double buffer + BPM crossfade (rubato) |
| 6 — Download Manager | AudioSourceProvider + загрузки + ID3 |
| 7 — AutoEQ + Analysis | AutoEQ база + BPM/ONNX + Infinite Wave |
| 8 — Wi-Fi Transfer | axum сервер + web UI |
| 9 — Plugin System | Rhai sandbox + JSON манифест |
| 10 — Backup + Import | Google OAuth + Drive + импорт Spotify/ЯМ |

---

## Целевые устройства

- Android 12+ (API 31) — полный Liquid Glass (AGSL, RenderEffect)
- Android 10–11 — деградация UI до `BlurMaskFilter`, функциональность полная
- Arch Linux (dev) — тесты Rust-ядра через `cargo test` без Android

---

*Этот файл — живой документ. Обновляется при переходе к следующему этапу Roadmap.*