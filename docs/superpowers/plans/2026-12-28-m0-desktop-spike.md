# M0 · Спайк рабочего слоя — план реализации

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** работающее Tauri-приложение, чьё окно живёт на слое рабочего стола основного монитора поверх обоев, прячет родные иконки (и возвращает их при выходе) и рисует стекло поверх настоящих обоев.

**Architecture:** Tauri 2 (Rust + vanilla TS). Безрамочное окно встраивается в окно-хозяин рабочего стола Windows (Progman/WorkerW, содержащий `SHELLDLL_DefView`) как дочернее, разворачивается на основной монитор и забирает фон обоев через команду `wallpaper_info`. Список иконок `SysListView32` скрывается/показывается через Win32; флаг в состоянии на случай аварийного завершения.

**Tech Stack:** Rust 1.95 (MSVC), Tauri 2.13, `windows` crate (Win32), vanilla TypeScript + Vite 8.

**Spec:** `docs/superpowers/specs/2026-12-28-deskcontainers-design.md` (§3.1, §3.11, §3.12, §4, §6, §7 M0, §8)

## Global Constraints

- Только Windows 11; целевой монитор — основной; приложение однопользовательское, личный проект.
- Стекло — настоящее: обои рисуются фоном страницы, карточки — `backdrop-filter: blur`.
- Родные иконки скрываются на время работы и обязаны вернуться при выходе/паузе; после краша — восстановление при следующем запуске.
- Никаких сетевых вызовов на M0; агент не трогаем.

## Review Focus

- Окно не должно попадать в панель задач и Alt+Tab, но обязано оставаться видимым после Win+D / «Показать рабочий стол» и кликабельным.
- Если окно-хозяин рабочего стола не найден (нестандартная оболочка, Windows 11 сборка с другим деревом окон) — приложение не падает, а работает как обычное нижнее окно (fallback) и пишет причину в лог.
- Закрытие приложения любым штатным способом (крестик/Alt+F4/выход из трея позже) возвращает иконки; повторный запуск после краша с флагом `iconsHidden` сначала показывает иконки, затем прячет заново.
- Обои: путь с кириллицей/пробелами, нестандартное расширение, отсутствующий файл (однотонный фон из реестра), смена обоев во время работы не ломает окно.
- Скрытие иконок не должно затрагивать панель задач и другие окна проводника.

---

### Task 1: Идентичность проекта и окно под рабочий стол

**Files:**
- Modify: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`
- Remove: `src-tauri/src/greet`-команда и `tauri-plugin-opener` из зависимостей (не нужны)

**Interfaces:**
- Produces: crate `deskcontainers_lib`; окно с label `main`; конфиг окна: `visible: false`, `decorations: false`, `skipTaskbar: true`, `resizable: false`, `width: 1280`, `height: 720`, `title: "DeskContainers"`.

- [x] **Step 1:** Переименовать пакеты: `package.json` → `deskcontainers`; `Cargo.toml` → `name = "deskcontainers"`, `[lib] name = "deskcontainers_lib"`, `main.rs` вызывает `deskcontainers_lib::run()`.
- [x] **Step 2:** Обновить `tauri.conf.json`: `productName: "DeskContainers"`, окно `main` с параметрами из Interfaces, убрать `withGlobalTauri` (не нужен).
- [x] **Step 3:** Убрать из `lib.rs` команду `greet` и `tauri_plugin_opener` из `Cargo.toml`/`lib.rs`; в `capabilities/default.json` оставить `core:default`.
- [x] **Step 4 (verify):** `cargo check` в `src-tauri` — без ошибок.
- [x] **Step 5 (commit):** `git add -A && git commit -m "chore: rename to DeskContainers and configure desktop window"`

### Task 2: Модуль `desktop` — встраивание окна в слой рабочего стола

**Files:**
- Create: `src-tauri/src/desktop.rs`
- Modify: `src-tauri/Cargo.toml` (добавить `windows`, `log`, `simple-logger`/`fern` или минимальный свой логгер), `src-tauri/src/lib.rs` (в `setup` вызывать attach)

**Interfaces:**
- `pub fn attach_to_desktop(hwnd: isize) -> AttachResult` где `AttachResult { attached: bool, host: String, detail: String }` — ищет `SHELLDLL_DefView` (сначала среди детей `Progman`, затем перебором top-level `WorkerW`), берёт её родителя как хозяина, `SetParent(hwnd, host)`, стиль `WS_CHILD`, ставит окно на весь основной монитор (`GetSystemMetrics(SM_CXSCREEN/SM_CYSCREEN)`), `HWND_BOTTOM`, `ShowWindow(SW_SHOW)`. Если хозяин не найден — top-level fallback: позиция `(0,0,w,h)`, `HWND_BOTTOM`, `ShowWindow`.
- `pub fn primary_size() -> (i32, i32)`
- `pub fn desktop_icons_listview() -> Option<isize>` — `SysListView32` внутри `SHELLDLL_DefView`.

- [x] **Step 1:** Добавить `windows = { version = "0.62", features = ["Win32_Foundation", "Win32_UI_WindowsAndMessaging", "Win32_UI_Shell", "Win32_Graphics_Gdi", "Win32_System_Registry", "Win32_System_LibraryLoader"] }`.
- [x] **Step 2:** Написать `desktop.rs` с поиском хозяина: `find_defview()` — рекурсивный обход детей `Progman`; если пусто — `EnumWindows` по классу `WorkerW` и поиск `SHELLDLL_DefView` среди детей.
- [x] **Step 3:** `attach_to_desktop`: `SetWindowLongPtrW(GWLP_STYLE, (style & !(WS_POPUP|WS_OVERLAPPEDWINDOW|WS_CAPTION|WS_THICKFRAME)) | WS_CHILD | WS_VISIBLE)`, `SetParent`, `SetWindowPos(HWND_BOTTOM, 0, 0, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW)`, `ShowWindow`.
- [x] **Step 4:** В `lib.rs` в `Builder::setup`: `window.hwnd()`, вызвать `attach_to_desktop`, залогировать `AttachResult`.
- [x] **Step 5 (verify):** `npm run tauri dev` → окно накрывает основной монитор с контентом приложения; в панели задач кнопки нет; Alt+Tab не показывает; Win+D не скрывает окно; другие окна рисуются поверх. Записать фактический `host` в лог.
- [x] **Step 6 (commit):** `git add -A && git commit -m "feat: attach window to desktop layer on primary monitor"`

### Task 3: Скрытие/возврат родных иконок с восстановлением после сбоя

**Files:**
- Modify: `src-tauri/src/desktop.rs`, `src-tauri/src/lib.rs`
- Create: `src-tauri/src/state.rs` (флаг `icons_hidden` в `%LOCALAPPDATA%\DeskContainers\state.json`)

**Interfaces:**
- `pub fn set_icons_visible(visible: bool) -> bool` — `ShowWindow(listview, SW_SHOW/SW_HIDE)`, true если окно найдено.
- `state::get_icons_hidden() -> bool`, `state::set_icons_hidden(bool)` — атомарная запись JSON.
- Tauri-команды: `icons_visible(visible: bool)` для ручной проверки.

- [x] **Step 1:** `state.rs`: чтение/запись `%LOCALAPPDATA%\DeskContainers\state.json` (`{"iconsHidden": bool}`), отсутствие файла = `false`.
- [x] **Step 2:** В `setup`: если `icons_hidden == true` с прошлого запуска — `set_icons_visible(true)` (уборка), затем `set_icons_visible(false)` и `set_icons_hidden(true)`.
- [x] **Step 3:** На `RunEvent::Exit` (и `ExitRequested`): `set_icons_visible(true)`, `set_icons_hidden(false)`.
- [x] **Step 4 (verify):** запустить, убедиться что иконки исчезли, окно на месте; закрыть (Alt+F4) — иконки вернулись; убить процесс диспетчером задач — иконки скрыты, следующий запуск возвращает и приложение снова прячет; проверить `state.json`.
- [x] **Step 5 (commit):** `git add -A && git commit -m "feat: hide native desktop icons while running with crash recovery"`

### Task 4: Фон обоев и проверка стекла

**Files:**
- Create: `src-tauri/src/wallpaper.rs`
- Modify: `src-tauri/src/lib.rs` (команда `wallpaper_info`), `src/main.ts`, `src/styles.css`, `index.html`

**Interfaces:**
- `#[tauri::command] fn wallpaper_info() -> WallpaperInfo`
- `WallpaperInfo { data_url: Option<String>, color: String }` — data URL картинки (`data:image/<mime>;base64,...`) или `None`; `color` — `#rrggbb` из реестра `HKCU\Control Panel\Colors\Background` (fallback `#0b1220`).
- `src/main.ts`: получает `wallpaper_info`, ставит фон `document.documentElement.style.backgroundImage = url(data_url)`, `backgroundSize: cover`, `backgroundColor: color`.

- [x] **Step 1:** `wallpaper.rs`: `SystemParametersInfoW(SPI_GETDESKWALLPAPER)` → путь; чтение файла; mime по расширению (`.jpg/.jpeg/.png/.bmp/.webp`, иначе `image/bmp`); байты в base64 (`base64` crate). Цвет — чтение `HKCU\Control Panel\Colors\Background` (строка `"r g b"`), fallback.
- [x] **Step 2:** Команда `wallpaper_info` в `lib.rs`.
- [x] **Step 3:** `index.html` — минимальная страница-заглушка с фоном обоев, парой стеклянных карточек-заглушек (из `docs/mockups/02-main-desktop-v2.html`: стекло, blur, радиус 26) и строкой статуса встраивания.
- [x] **Step 4 (verify):** запустить: фон совпадает с обоями; карточки размывают обои под собой (стекло работает в WebView2); подставить в реестр на время теста отсутствующий путь? (нет — проверить fallback, переименовав временно копию обоев командой не получится; проверить хотя бы `color` код юнит-тестом парсинга строки `"r g b"`).
- [x] **Step 5 (commit):** `git add -A && git commit -m "feat: render real wallpaper behind glass cards"`

### Task 5: Отчёт спайка и фиксация приёмов

**Files:**
- Create: `docs/superpowers/notes/2026-12-28-m0-spike.md`
- Modify: `docs/superpowers/specs/2026-12-28-deskcontainers-design.md` (только если факты разошлись с дизайном)

- [x] **Step 1:** Описать в отчёте: найденное дерево окон рабочего стола Windows 11, какой приём встраивания сработал, поведение Win+D/панели задач/Alt+Tab, где живёт `SysListView32`, как проверено восстановление иконок, результат стекла.
- [x] **Step 2:** Если реальность разошлась с §4/§8 дизайна — поправить дизайн-док и отметить в отчёте.
- [x] **Step 3 (commit + push):** коммит отчёта, `git push origin main`.
