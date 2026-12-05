<div align="center">

<img src="apps/desktop/resources/icon.svg" width="128" alt="Иконка Codync">

# Codync

**Открытая альтернатива Grok Bot.**<br>
Ваши агенты и подписки — Claude Code, Codex, Gemini CLI, Cursor и ещё 40+ — как коллеги, которым
можно написать с телефона.


[Website](https://www.codync.dev) · [Docs](https://www.codync.dev/docs) · [Compare](https://www.codync.dev/compare) · [Launch film](https://youtu.be/QAhyZWpV70U) · [X @trycodync](https://x.com/trycodync) · <ins>[Support Codync ☕](https://ko-fi.com/leepokai)</ins>

[![Star Codync on GitHub](https://img.shields.io/github/stars/leepokai/Codync?style=social&label=Star)](https://github.com/leepokai/Codync/stargazers)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/leepokai)<br>
<sub>Free, open source, no paid tier. A ⭐ is how others find it; a ☕ keeps it going.</sub>

[![App Store](https://img.shields.io/badge/App_Store-iOS-0D96F6?logo=apple&logoColor=white)](https://apps.apple.com/app/codync/id6760984418)
[![Homebrew](https://img.shields.io/badge/Homebrew-codync-FBB040?logo=homebrew&logoColor=white)](https://github.com/leepokai/homebrew-codync)
[![Discord](https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/KBAX3Qznxh)
[![Feishu China](https://img.shields.io/badge/Feishu-China_community-3370FF)](https://applink.feishu.cn/client/chat/chatter/add_by_link?link_token=49eq6f1e-ef72-40d8-aaf9-9864ee289ba3)
[![Release](https://img.shields.io/github/v/release/leepokai/Codync?color=black)](https://github.com/leepokai/Codync/releases/latest)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue)](LICENSE)
<br>
![iOS](https://img.shields.io/badge/iOS-18+-black?logo=apple)
![macOS](https://img.shields.io/badge/macOS-14+-black?logo=apple)
![Windows](https://img.shields.io/badge/Windows-x64-black?logo=windows&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-x86__64%20%7C%20arm64-black?logo=linux&logoColor=white)
![Rust](https://img.shields.io/badge/host-Rust-B7410E?logo=rust)
![Swift](https://img.shields.io/badge/iPhone-SwiftUI-F05138?logo=swift&logoColor=white)
![Electron](https://img.shields.io/badge/desktop-Electron-47848F?logo=electron&logoColor=white)

<a href="https://youtu.be/QAhyZWpV70U"><img src="docs/screenshots/launch-film.jpg" width="760" alt="Watch the Codync launch film on YouTube (1:45)"></a>

<img src="docs/screenshots/desktop-macos.png" width="760" alt="Codync desktop app on macOS: bots on two computers in the sidebar, one waiting for approval, and a group chat where three bots answer about shipping a change">

<a href="https://apps.apple.com/app/codync/id6760984418"><img src="https://developer.apple.com/assets/elements/badges/download-on-the-app-store.svg" height="40" alt="Download on the App Store"></a>
<a href="https://play.google.com/store/apps/details?id=com.pokai.Codync.android"><img src="web/public/google-play-badge.svg" height="40" alt="Get it on Google Play"></a>
<a href="https://github.com/leepokai/Codync/releases/latest/download/codync-macos.dmg"><img src="https://img.shields.io/badge/macOS-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white" height="40" alt="Download for macOS"></a>
<a href="https://github.com/leepokai/Codync/releases/latest/download/codync-windows-x64.exe"><img src="https://img.shields.io/badge/Windows_x64-000000?style=for-the-badge&amp;logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0wIDBoMTF2MTFIMHptMTMgMGgxMXYxMUgxM3pNMCAxM2gxMXYxMUgwem0xMyAwaDExdjExSDEzeiIvPjwvc3ZnPg==&amp;logoColor=white" height="40" alt="Download for Windows x64"></a>
<a href="https://github.com/leepokai/Codync/releases/latest/download/codync-linux-x86_64.AppImage"><img src="https://img.shields.io/badge/Linux_x86__64-000000?style=for-the-badge&amp;logo=linux&amp;logoColor=white" height="40" alt="Download for Linux x86_64"></a>
<a href="https://github.com/leepokai/Codync/releases/latest/download/codync-linux-arm64.AppImage"><img src="https://img.shields.io/badge/Linux_ARM64-000000?style=for-the-badge&amp;logo=linux&amp;logoColor=white" height="40" alt="Download for Linux ARM64"></a>

macOS: Apple Silicon + Intel (DMG) · Windows: x64 installer · Linux: AppImage · [All downloads](https://github.com/leepokai/Codync/releases/latest)

</div>

> Это форк [leepokai/Codync](https://github.com/leepokai/Codync) с прототипом **консоли
> агентов** для рабочего стола. Английский оригинал README сохранён без изменений:
> [README.en.md](README.en.md).
>
> Ветка с нашими изменениями: `feature/agent-console` (консоль агентов — `58e0b205`, панель
> pi-watch — `7a453de9`). Она не влита в `main` и не опубликована как релиз.

## Что такое Codync

Codync превращает CLI-агентов, установленных на компьютере, в постоянных **ботов**, которым
можно поручать работу из iPhone, приложения для macOS/Windows/Linux или терминала — как
коллеге. Выбрали бота, написали задачу, убрали телефон; когда бот закончил или просит
подтверждение, приходит уведомление.

Ключевые возможности исходного проекта:

- **Бесплатно и открыто.** Apache 2.0, без подписки и платных тарифов.
- **Своя подписка.** Боты работают на тех планах Claude, ChatGPT и других провайдеров, под
  которыми уже авторизованы ваши агенты на вашем компьютере. Codync не обращается к API
  провайдера с вашим логином.
- **Любой агент.** Claude Code, Codex, Cursor, Gemini, Copilot, OpenCode, Pi, Grok Build и
  ещё ~40 агентов из [ACP registry](https://agentclientprotocol.com/registry). Установленные
  находятся автоматически, остальные подгружаются при первом использовании; у каждого бота
  свой агент.
- **Много ботов — одна команда.** Боты работают параллельно, каждый со своим агентом,
  каталогом проекта и правилами подтверждений. Несколько ботов можно собрать в **групповой
  чат**: они отвечают по очереди, `@имя` выбирает, кто ответит. На любое сообщение можно
  ответить цитатой.
- **Хост на Rust.** `codync-host` — один небольшой бинарник для macOS, Windows и Linux
  (на Linux статический): ведёт агентов, хранит переписку в SQLite и обслуживает все клиенты.
- **Приложение под каждый тип устройства.** Нативный SwiftUI на iPhone, одно приложение для
  Mac, Windows и Linux (Electron) и терминальный интерфейс для SSH.
- **Доступ откуда угодно.** Облачный ретранслятор на Cloudflare бесплатный, трафик
  зашифрован end-to-end между телефоном и компьютером; в одной сети или через Tailscale
  телефон подключается напрямую.
- **Все компьютеры в одном приложении.** iPhone показывает компьютеры аккаунта; доступ к
  каждому подтверждается отдельно на самом компьютере (QR-код или 6-значный код).
- **Удалённый экран и голосовые вызовы.** Экран компьютера на iPhone по WebRTC; боты могут
  пользоваться экраном через встроенный инструмент `computer`; с ботом можно говорить
  голосом.
- **Приватные уведомления.** Текст push запечатан ключом телефона, ретранслятор видит только
  шифртекст.

### Платформы

| | Платформа | Приложение | Возможности |
|---|---|---|---|
| 📱 | iPhone | Нативный SwiftUI | Чаты с ботами, подтверждения, push, Live Activity, виджеты, удалённый экран, голосовые вызовы |
| 💻 | macOS | Desktop (Electron), меню-бар и окно | Запускает хост, окно чата, лимиты в меню-баре, сопряжение iPhone |
| 🪟 | Windows | Desktop (Electron), трей и окно | Запускает хост, окно чата, сопряжение iPhone (удалённого экрана пока нет) |
| 🐧 | Linux | Desktop (Electron), трей и окно | Окно чата, сопряжение iPhone; хост работает и на headless-серверах |
| ⌨️ | Терминал | `codync-host tui` | Переписка с ботами из любого терминала, в том числе по SSH |

### Как это устроено

```text
Удалённый клиент ⇄ зашифрованный канал (напрямую или Cloudflare в cloud/) ⇄ codync-host ⇄ ACP-агент
Локальный клиент / SSH ⇄ loopback HTTP + SSE                                  ⇄ codync-host
Уведомления хоста → воркер APNs (relay/) → iPhone
```

- **Боты** — имя, аватар, постоянные инструкции, агент, каталог проекта и политика
  подтверждений. У каждого бота один постоянный чат; сессии агента под ним возобновляются или
  перезапускаются.
- **Групповые чаты** — несколько ботов и вы; каждый ответ идёт в своей сессии, боты могут
  реагировать друг на друга.
- **Боты могут просить помощи друг у друга** через встроенный MCP-сервер `team`.
- **Чат показывает главное** — ваши сообщения, итоговый ответ хода, карточки подтверждений;
  все вызовы инструментов и планы — в «Полной переписке».
- **Агенты определяются автоматически** — хост наполняет PATH из вашего login-shell, находит
  установленные агенты и предпочитает их нативный режим ACP.
- **Лимиты использования** читаются из установленных агентов и их локальных файлов; телефон,
  виджеты и меню-бар показывают результат.
- **Push** идёт через маленький ретранслятор, который хранит ключ APNs; хост хранит только
  зашифрованные тикеты устройств.

### Установка

Сборки этого форка — Linux x86_64: приложение (AppImage) и хост. Они лежат в релизах форка:
[GitHub](https://github.com/zerospirit79/Codync/releases) и
[altlinux.space](https://altlinux.space/zerospirit/Codync/releases). macOS, Windows и iOS
собираются только в исходном проекте — их берите из его релизов (ссылки ниже).

**Одной строкой** (Linux):

```bash
# релиз на GitHub
curl -fsSL https://raw.githubusercontent.com/zerospirit79/Codync/main/packaging/install.sh | sh

# релиз на altlinux.space
curl -fsSL https://altlinux.space/zerospirit/Codync/raw/branch/master/packaging/install.sh | \
  CODYNC_RELEASES_URL=https://altlinux.space/zerospirit/Codync/releases sh
```

Скрипт ставит хост и, если есть графическая сессия, приложение для рабочего стола (вместе с
`.desktop` и регистрацией обработчика `codync://`); для серверов и headless-машин добавьте
`sh -s -- --host-only`. Повторный запуск обновляет установку. Если на выбранной площадке нет
релиза с файлами, скрипт честно скажет об этом — тогда опубликуйте релиз там или задайте
`CODYNC_VERSION=v2.57.0` (и `CODYNC_RELEASES_URL` для другой площадки).

- **macOS** — [codync-macos.dmg](https://github.com/leepokai/Codync/releases/latest/download/codync-macos.dmg)
  или `brew install --cask leepokai/codync/codync` (из исходного проекта).
- **Windows** — [codync-windows-x64.exe](https://github.com/leepokai/Codync/releases/latest/download/codync-windows-x64.exe);
  установщик пока не подписан, SmartScreen спросит подтверждение (из исходного проекта).
- **iPhone** — [App Store](https://apps.apple.com/app/codync/id6760984418), затем QR-код из
  «Pair iPhone…» на компьютере или `codync-host pair`.
- **Linux** — тот же скрипт ставит хост и AppImage; вручную — файлы из
  [релизов форка](https://github.com/zerospirit79/Codync/releases) (`codync-linux-x86_64.AppImage`
  и `codync-host-linux-x86_64.tar.gz`).

```bash
codync-host install   # служба systemd --user (Linux) или launchd (macOS)
codync-host pair      # QR-код в терминале
codync-host tui       # переписка с ботами из терминала
```

Данные лежат в `~/.codync`. Полный список команд и переменных окружения — в
[README.en.md](README.en.md#codync-host).

---

## Наши изменения: консоль агентов

В desktop-приложение Codync добавлен экран **Agent console** («Консоль агентов»). Он
показывает, что установлено и что запущено на этом компьютере, чем занят исполнитель `pi`, и
умеет восстанавливать запущенных агентов при входе в систему.

Экран открывается из иконки терминала в шапке сайдбара (и из compact-rail), состоит из
четырёх вкладок:

### Агенты

- Все CLI-агенты из каталога ACP, который Codync уже ведёт (Claude Code, Codex, Kimi Code,
  OpenCode, Pi, Qwen), плюс `maki`, `aider`, `goose` вне каталога: путь, описание, запущенные
  экземпляры.
- Инструменты `pi-watch`, `pi-check`, `pi-log`, `pi-wait`, `pi-start`, `pi-stop`,
  `pi-archive` — открываются в терминале.
- Каждого агента можно открыть в терминале, остановить его процессы; запуск с включённым
  «Восстанавливать при входе» запоминается.

### Процессы

- Все процессы пользователя из `/proc`: pid, ppid, команда, каталог, время старта, TTY, тип
  (`agent`, `terminal`, `codync`, `other`).
- Фильтр «Агенты и терминалы» / «Всё», поиск по имени, команде, каталогу и pid.
- Кнопки «Терминал» (открыть терминал в каталоге процесса) и «Остановить» (SIGTERM, затем
  SIGKILL). Сюда попадают сторонние TUI: `opencode`, `codex`, `maki`, `kimi`, `pi`, их
  pty-демоны и терминалы.

### Задачи pi

Повторяет то, что печатает `pi-watch`, но без запуска `pi` и его TUI:

- каталоги задач `~/compat` и `~/poligon` (или `CODYNC_PI_ROOTS`), запущенные `pi` по
  каталогу, последняя сессия, `PROGRESS.md`, файлы фаз, последний `PI-EXIT`;
- **этап** — полоса фаз и чипы: принятые фазы берутся из `PROGRESS.md`, текущая — из
  `.pi_runs`;
- **состояние** — работает ли `pi` и с какого времени, что выполняется или обдумывается
  сейчас, счётчики вызовов, ошибок и токенов, предупреждение о зацикливании с порогами
  `pi-watch`;
- **сколько прошло** — длительность текущей фазы и оценка «~N до конца» по темпу принятых
  фаз; у остановленной задачи последняя фаза заканчивается на её последней активности, а не
  продолжает считаться до текущего момента;
- **прогресс** — `выполнено/всего`, сколько осталось, полоса и отметки фаз;
- лента сессии с листанием по сессиям (аналог `[` и `]`), режимом «кратко/полно» и временем
  событий, кодами выхода; рядом — `PROGRESS.md`.

Кнопки «Запустить фазу», «Продолжить» и «Остановить pi» вызывают пользовательские
`pi-start` и `pi-stop`. Консоль сама никогда не запускает модель.

### Восстановление

- Статус службы `codync-agent-console.service` (systemd `--user`), список запомненных
  запусков, включение и выключение автозапуска, кнопка «Восстановить сейчас».

### Скриншоты

| | |
|---|---|
| ![Агенты](docs/prototype/screenshots/agents.png) | ![Инструменты pi](docs/prototype/screenshots/agents-tools.png) |
| ![Процессы](docs/prototype/screenshots/processes.png) | ![Все процессы](docs/prototype/screenshots/processes-all.png) |
| ![Задачи pi](docs/prototype/screenshots/pi.png) | ![Восстановление](docs/prototype/screenshots/restore.png) |

Подробное описание экрана — [docs/guides/agent-console.md](docs/guides/agent-console.md),
история прототипа, проверки и открытые вопросы — [docs/prototype/report.md](docs/prototype/report.md).

### Что добавлено в код

Новые методы хоста в `host/src/api/console.rs` (все — только для этого компьютера; в
`devices.rs` они в `LOCAL_ONLY`, телефон их не получает):

| Метод | Что делает |
|---|---|
| `consoleAgents` | установленные агенты, их пути и запущенные экземпляры, инструменты `pi-*` |
| `consoleProcesses` | процессы пользователя из `/proc` |
| `consolePiWatch` | задачи pi: фазы, `.pi_runs`, сессии, сводка, `PROGRESS.md` |
| `consolePiLog` | лента событий одной сессии |
| `consolePiAction` | `start` / `continue` / `stop` через `pi-start` и `pi-stop` |
| `consoleOpenTerminal` | терминал в каталоге процесса или задачи |
| `consoleStartAgent` | запуск агента в терминале (и запоминание для автозапуска) |
| `consoleStopProcess` | остановка процесса (SIGTERM, затем SIGKILL) |
| `consoleAutostart` | статус службы восстановления и список запусков |
| `consoleSetAutostart` | включить или выключить службу |
| `consoleRemoveLaunch` | убрать запуск из списка |
| `consoleRestoreNow` | восстановить запомненные запуски сейчас |
| `consoleState` | файл состояния консоли |

Модули хоста:

| Файл | Что внутри |
|---|---|
| `host/src/console/processes.rs` | чтение `/proc`, типы процессов, дерево предков, остановка, запуск терминала (`ptyxis` → `kgx` → `xterm`) |
| `host/src/console/agents.rs` | агенты из ACP-каталога плюс `maki`/`aider`/`goose`, счётчики запущенных, список `pi-*` |
| `host/src/console/pi.rs` | задачи, сессии, лента, `PROGRESS.md`, `phases`, `.pi_runs`, `PI-EXIT`, `pi-start`/`pi-stop` |
| `host/src/console/autostart.rs` | `agent-console.json`, unit `codync-agent-console.service`, `console restore` |
| `host/src/console/mod.rs` | состояние консоли в `$CODYNC_HOME` |
| `host/src/main.rs` | команды `codync-host console restore` и `console list` |

Интерфейс — `apps/desktop/src/renderer/views/console/` (React): `AgentConsoleView`, `AgentsPane`,
`ProcessesPane`, `PiPane`, `PiStatus`, `PiFeed`, `RestorePane`, `pi-watch.ts` и `console.css`.
E2E-проверка — `apps/desktop/e2e/console.spec.ts`.

### Автозапуск и восстановление

1. Запустите агента из вкладки «Агенты» с включённым «Восстанавливать при входе» — запуск
   попадёт в `$CODYNC_HOME/agent-console.json`.
2. Включите «Восстанавливать при входе» на вкладке «Восстановление» — консоль запишет
   `~/.config/systemd/user/codync-agent-console.service`:

   ```ini
   [Unit]
   Description=Codync agent console: restore the agents it launched
   After=graphical-session.target

   [Service]
   Type=oneshot
   ExecStart="/path/to/codync-host" console restore
   Environment="CODYNC_HOME=/home/you/.codync"

   [Install]
   WantedBy=default.target
   ```

   затем выполнит `systemctl --user daemon-reload` и `systemctl --user enable`.

3. «Восстановить сейчас» (или `codync-host console restore`) ждёт до 45 секунд графическую
   сессию, пропускает уже запущенных агентов в том же каталоге и открывает остальных через
   терминал.

Сам хост Codync уже стартует при входе через свой юнит `codync-host.service`; новая служба
добавляет только агентов, запущенных из консоли. Каталог для юнита можно переопределить
переменной `CODYNC_CONSOLE_UNIT_DIR` (тесты и sandbox).

## Сборка и запуск прототипа

Нужны Rust (edition 2024, 1.91+) и Node.js 20+.

```bash
# хост
cd host
cargo build
cargo test

# приложение для рабочего стола
cd ../apps/desktop
npm ci
npm run dev
```

`npm run dev` в связанном worktree поднимает **sandbox**: свой хост на свободном порту
19300–19399, данные в `~/.codync-dev-<имя>`, рабочий хост на 19222 и `~/.codync` не
затрагиваются. В приложении: иконка терминала в шапке сайдбара → **Agent console**.
`CODYNC_DEBUG_OPEN=console` открывает экран сразу.

На Wayland без XWayland нужен флаг:

```bash
CODYNC_ELECTRON_ARGS='--ozone-platform=wayland' \
XDG_RUNTIME_DIR=/run/user/$(id -u) WAYLAND_DISPLAY=wayland-0 \
DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u)/bus \
npm run dev -- --cdp
```

Проверки перед коммитом:

```bash
cd host && cargo test --bin codync-host console   # 13 тестов консоли
cd apps/desktop && npm run typecheck
LC_ALL=en_US.UTF-8 npm test                        # 405 тестов
npx playwright test -c e2e/playwright.config.ts console.spec.ts
```

`cargo fmt` и `cargo clippy` в окружении, где делался прототип, не были установлены;
их стоит прогнать в CI.

## Ограничения прототипа и что осталось

- **Только рабочий стол.** Экран есть в desktop-приложении; iOS, Android и терминальный
  интерфейс его не показывают. Для телефона нужен отдельный read-only срез и решение о
  правах устройства.
- **Данные процессов.** На Linux картина полная (из `/proc`); на macOS используется `ps` с
  меньшим числом колонок; на Windows `consoleProcesses` отвечает `supported: false`.
- **Терминал — внешний.** Консоль открывает системный эмулятор (`ptyxis`/`kgx`/`xterm`), а не
  встраивает PTY в окно. Встраивание PTY — следующий шаг, если агенты должны жить в одном
  окне.
- **`pi` не запускается.** Консоль и её тесты не поднимают `pi` и его TUI. Кнопки
  «Запустить фазу» и «Продолжить» реализованы через `pi-start`, но их end-to-end запуск
  остаётся за пользователем. В панели pi нет блока стендов Poligon из TUI.
- **Прототип, не релиз.** Версия не поднималась, ветка не пушилась и не вливалась в `main`.
  Unit автозапуска в sandbox указывает на debug-бинарь worktree; для постоянной работы нужен
  установленный `codync-host`.
- **Следующий этап** — отдельный Android-клиент на C++ через Tailscale; оценка и план в
  [docs/prototype/report.md](docs/prototype/report.md#этап-2-android-клиент-на-c-через-tailscale).

## Обновление из upstream и куда пушить

В репозитории три remote:

- `origin` — форк на GitHub, **zerospirit79/Codync** (`git@github.com:zerospirit79/Codync`);
- `altlinux` — зеркало форка на **altlinux.space** в Gitea
  (`ssh://forgejo@altlinux.space/zerospirit/Codync.git`);
- `upstream` — исходный проект **leepokai/Codync** (`https://github.com/leepokai/Codync`).

Ветки: рабочая — `master`, в неё влит `feature/agent-console` и наши правки. GitHub-форк
принимает её как `main` (там это основная ветка), altlinux.space — как `master`. Поэтому
пушим одну и ту же ветку под двумя именами.

Если `upstream` или `altlinux` ещё не добавлены:

```bash
git remote add upstream https://github.com/leepokai/Codync.git
git remote add altlinux ssh://forgejo@altlinux.space/zerospirit/Codync.git
```

Подтянуть изменения исходного проекта и перенести на них нашу ветку:

```bash
git fetch upstream
git checkout master
git merge upstream/main                  # или git pull --rebase upstream main
git push origin master:main              # GitHub-форк
git push altlinux master                 # altlinux.space
```

Ветку разработки пушим так же в оба места, ребейзом на `master`:

```bash
git checkout feature/agent-console
git rebase master                        # или git merge master
git push origin feature/agent-console
git push altlinux feature/agent-console  # если нужна и там
```

Ветка разработки исходного проекта — `dev`; для неё те же команды с `upstream/dev`.

Релизы собираются из `master`: тег `v2.57.0` и файлы из `~/codync-release-2.57.0/`
публикуются отдельно на GitHub и на altlinux.space (см. «Установка»).

Ветка разработки исходного проекта — `dev`; для неё те же команды с `upstream/dev`.

## Лицензия

Apache 2.0 (см. [NOTICE](NOTICE)); версии до 2.11.0 распространялись по MIT. Имя, логотип
Codync и облачный ретранслятор Codync Cloud лицензией не покрыты: см. [TRADEMARK.md](TRADEMARK.md).
