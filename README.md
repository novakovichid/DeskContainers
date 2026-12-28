# DeskContainers

Умные стеклянные контейнеры для рабочего стола Windows 11: категории, которые сами раскладывают содержимое по правилам и с помощью узкого ИИ-агента, порталы-папки, сворачивание в пилюли и настраиваемый вид.

- Дизайн: [docs/superpowers/specs/2026-12-28-deskcontainers-design.md](docs/superpowers/specs/2026-12-28-deskcontainers-design.md)
- Макеты (открывать в браузере): [docs/mockups/](docs/mockups/)
- Заметки спайков: [docs/superpowers/notes/](docs/superpowers/notes/)
- Планы: [docs/superpowers/plans/](docs/superpowers/plans/)

Статус: M0–M5 пройдены: рабочий слой, объекты стола, умные категории и настройки, порталы, пилюли, перетаскивание, агент, анимации. Дальше — шлифовка по мелочам.

## Разработка

Нужны Node.js 24+, Rust 1.95+ (MSVC), WebView2 Runtime (есть в Windows 11).

```powershell
npm install
npm run tauri dev        # обычный запуск через Tauri CLI
```

Быстрая итерация без Tauri CLI: поднять Vite и запустить debug-бинарь (он грузит `http://localhost:1420`):

```powershell
npm run dev
# в соседнем терминале:
cargo build --manifest-path src-tauri/Cargo.toml
.\src-tauri\target\debug\deskcontainers.exe
```

Служебные переменные:

- `DC_AUTOCLOSE_MS=6000` — приложение само закрывается через N мс и возвращает родные иконки (для проверок).
- Состояние «иконки скрыты нами»: `%LOCALAPPDATA%\DeskContainers\state.json`.

Приложение на время работы прячет родные иконки рабочего стола и возвращает их при выходе; после аварийного завершения следующий запуск восстанавливает всё сам.
