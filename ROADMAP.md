# LiquidPlayer — Roadmap

### Этап 1 — MVP Audio
- `symphonia` декодирует MP3/FLAC → `oboe` выводит звук.
- `rusqlite` создаёт БД.
- Сканирование папки `/Music`.

**Результат:** Играет звук через JNI

### Этап 2 — Kotlin Shell
- `UniFFI` биндинги.
- Минимальный Compose UI: список треков, кнопки play/pause/next.
- `ForegroundService` + `MediaSession`.

**Результат:** Управление из шторки

### Этап 3 — DSP Baseline
- Параметрический EQ (BiQuad), кроссфид, ring buffer для FFT.
- Realtime-поток изолирован.

**Результат:** EQ работает, FFT в Kotlin

### Этап 4 — Liquid Glass UI
- AGSL-шейдер размытия + преломления.
- FFT суббас → radius анимации.
- Palette API для цвета обложки.

**Результат:** Живой стеклянный интерфейс

### Этап 5 — Гапплесс + кроссфейд
- Двойной буфер декодирования.
- BPM-aware crossfade через `rubato`.

**Результат:** Плавное переключение треков

### Этап 6 — Менеджер загрузок
- `AudioSourceProvider` трейт.
- 1-2 встроенных провайдера (демо).
- Очередь загрузок в SQLite. ID3v2 теги.

**Результат:** Скачивание и теги

### Этап 7 — AutoEQ + анализ
- Офлайн-база AutoEQ (JSON).
- Фоновый `AnalysisQueue`: BPM, energy, ONNX-эмбеддинги.
- «Бесконечная волна».

**Результат:** Умный подбор музыки

### Этап 8 — Wi-Fi Transfer
- `axum` HTTP-сервер внутри `ForegroundService`.
- Web UI для браузера.
- Multipart upload.

**Результат:** Передача с Arch Linux

### Этап 9 — Плагины (Rhai)
- JSON-манифест провайдера + Rhai-скрипт.
- Sandbox, rate limiting.
- UI для установки плагинов.

**Результат:** Расширяемые источники

### Этап 10 — Бэкапы + Импорт
- Google OAuth2 (PKCE).
- Drive AppData.
- Импорт Spotify/ЯМ CSV.
- «Призрачные» треки.
- LRC тексты.

**Результат:** Полноценная экосистема