# GUI для агентов на базе Codync — прототип

Ветка: `feature/agent-console`, рабочее дерево (worktree) `agent-console`.
База: `main`, коммит `e34b319a` (клон `leepokai/Codync`).
Коммит прототипа: `HEAD` ветки (см. `git log -1`).
Ничего не запушено в GitHub; всё закоммичено локально.

## Что сделано

В существующее Electron-приложение Codync добавлен экран **Agent console** — одна шторка с
четырьмя вкладками:

- **Агенты** — все установленные на машине CLI-агенты (из каталога ACP, который Codync уже
  ведёт: Claude Code, Codex, Kimi Code, OpenCode, Pi, Qwen, плюс `maki` вне каталога), их
  пути и запущенные экземпляры; отдельный блок инструментов `pi-watch`, `pi-check`, `pi-log`,
  `pi-wait`, `pi-start`, `pi-stop`, `pi-archive`. Каждого можно открыть в терминале, остановить
  его процессы, а запуск с включённым «Восстанавливать при входе» запоминается.
- **Процессы** — все процессы пользователя из `/proc`: pid, ppid, команда, каталог, время
  старта, TTY, тип (`agent`, `terminal`, `codync`, `other`). Фильтр «Агенты и терминалы» /
  «Всё», поиск, кнопки «Терминал» (открыть терминал в каталоге процесса) и «Остановить»
  (SIGTERM, затем SIGKILL). Сюда попадают сторонние TUI: `opencode`, `codex`, `maki`,
  `kimi`, `pi`, их pty-демоны и терминалы.
- **Задачи pi** — то же, что показывает `pi-watch`: каталоги `~/compat` и `~/poligon` (или
  `CODYNC_PI_ROOTS`), запущенные `pi` по каталогу, последняя сессия, число ошибок инструментов,
  токены, лента событий, `PROGRESS.md`, файлы фаз, последний `PI-EXIT`. Кнопки «Запустить
  фазу», «Продолжить», «Остановить pi» вызывают пользовательские `pi-start`/`pi-stop`.
- **Восстановление** — статус `codync-agent-console.service` (systemd --user), список
  запомненных запусков, включение/выключение автозапуска и «Восстановить сейчас».

Скриншоты (сняты с работающего sandbox-прототипа):

![Агенты](screenshots/agents.png)

![Инструменты pi](screenshots/agents-tools.png)

![Процессы](screenshots/processes.png)

![Все процессы](screenshots/processes-all.png)

![Задачи pi](screenshots/pi.png)

![Восстановление](screenshots/restore.png)

## Архитектура

Переиспользовано:

- `host/src/agent/backends` — существующий каталог ACP-агентов (`hello.backends`), определение
  установленных CLI и их путей. Новый экран не заводит второй список агентов.
- `host/src/api` — тот же `POST /api/<method>` с bearer-токеном для локальных приложений;
  новые методы не меняют формат существующих.
- `apps/desktop` — существующая шторка `Sheet`, `ModalHeader`, `TabChoice`, `Button`,
  `Switch`, `AgentIcon`; экран открывается из иконки терминала в шапке сайдбара и из
  compact-rail.
- `~/.pi/agent/sessions` и каталоги задач — формат, который уже читает `pi-watch`; ничего в
  `~/.pi` не пишется.
- systemd --user — тот же механизм, которым уже запускается `codync-host.service`.

Добавлено в host:

| Файл | Что |
| --- | --- |
| `host/src/console/processes.rs` | чтение `/proc`, типы процессов, дерево предков, остановка, запуск терминала (`ptyxis` → `kgx` → `xterm`) |
| `host/src/console/agents.rs` | агенты из ACP-каталога + `maki`/`aider`/`goose`, счётчики запущенных, список pi-инструментов |
| `host/src/console/pi.rs` | задачи, сессии, лента, `PROGRESS.md`, фазы, `PI-EXIT`, `pi-start`/`pi-stop` |
| `host/src/console/autostart.rs` | `agent-console.json`, unit `codync-agent-console.service`, `console restore` |
| `host/src/api/console.rs` | методы `console*` |
| `host/src/console/mod.rs` | состояние консоли в `$CODYNC_HOME` |

Новые методы (все — только для этого компьютера; в `devices.rs` они в `LOCAL_ONLY`, телефон
их не получит):

`consoleAgents`, `consoleProcesses`, `consolePiWatch`, `consolePiLog`, `consolePiAction`,
`consoleOpenTerminal`, `consoleStartAgent`, `consoleStopProcess`, `consoleAutostart`,
`consoleSetAutostart`, `consoleRemoveLaunch`, `consoleRestoreNow`, `consoleState`.

Наблюдение за произвольными процессами — прямой обход `/proc` под uid пользователя: `comm`,
`cmdline`, `cwd`, `tty`, `stat` (ppid, starttime, btime). Агент определяется по имени команды
из списка известных CLI; «корень» процесса — ближайший предок-агент или терминал, поэтому
показываются и потомки (MCP-серверы, pty-демоны), а не только верхний процесс. cgroup/systemd
не понадобились: `/proc` даёт pid, каталог и старт без прав root.

Автозапуск:

- список запусков хранится в `$CODYNC_HOME/agent-console.json` (в sandbox — своя копия, не
  `~/.codync`);
- `consoleSetAutostart { enabled: true }` пишет
  `~/.config/systemd/user/codync-agent-console.service` с
  `ExecStart="<codync-host>" console restore`, `WantedBy=default.target`, затем
  `systemctl --user daemon-reload` и `enable`;
- `codync-host console restore` ждёт до 45 с графическую сессию, пропускает уже запущенных
  агентов в том же каталоге и открывает остальных через терминал;
- сам хост Codync уже стартует через `codync-host.service`; новый unit добавляет только
  агентов, запущенных из консоли.

## Что проверено

- `cargo check` — чисто; `cargo test --bin codync-host console` — 8 тестов, все проходят.
- `npm run typecheck` — чисто.
- `npm test` — проходит при `LC_ALL=en_US.UTF-8` (5 тестов падают на системной русской локали
  и падают так же без наших изменений; это проверка локализации, не консоли).
- `npx playwright test -c e2e/playwright.config.ts console.spec.ts` — проходит.
- API в живом sandbox-хосте (порт 19300): агенты (7 установленных), 345 процессов, 38 задач
  pi, лог сессии, открытие `ptyxis`, остановка процесса `sleep`, включение/выключение
  автозапуска (unit создан, `systemctl --user is-enabled` → `enabled`, затем `disable` и
  удаление), добавление/удаление запомненного запуска, `console restore` с пустым списком.
- `~/.codync/codync.db`, `~/.config/opencode`, `~/.pi` не изменялись. `pi` не запускался:
  кнопки старта/продолжения не нажимались, проверялись только чтение и API.

## Как запустить прототип

```sh
cd /home/shilovps/.local/share/opencode/worktree/14ece9/agent-console/apps/desktop
npm ci
# На Wayland без XWayland нужен флаг (добавлен в tools/dev.mjs):
CODYNC_ELECTRON_ARGS='--ozone-platform=wayland' \
XDG_RUNTIME_DIR=/run/user/$(id -u) WAYLAND_DISPLAY=wayland-0 \
DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u)/bus \
npm run dev -- --cdp
```

Sandbox сам берёт свободный порт 19300–19399, данные в `~/.codync-dev-agent-console`, рабочий
хост на 19222 и `~/.codync` не трогает. В приложении: иконка терминала в шапке слева →
**Agent console**. `CODYNC_DEBUG_OPEN=console` открывает экран сразу.

## Решения и открытые вопросы

- **Форк или ветка.** Сейчас — ветка `feature/agent-console` в клоне upstream. Если проект
  должен жить отдельно (своё имя, свои релизы), лучше форк с переименованием; если это
  прототип для upstream — ветка и PR. Это решение за пользователем.
- **pi и вход.** Запуск `pi` не проверялся: по условию задачи нельзя поднимать CLI-агента и
  упираться в карточку входа. Кнопки «Запустить фазу»/«Продолжить» реализованы через
  `pi-start`, но их end-to-end запуск оставлен на пользователя.
- **Терминал.** Сейчас открывается системный эмулятор (`ptyxis`/`kgx`/`xterm`), а не встроенный
  PTY. Встраивание PTY в окно (как в setup-терминале Codync) — следующий шаг, если агенты
  должны жить в одном окне.
- **Автозапуск.** Проверен на этой машине и выключен после проверки. Включать ли его постоянно —
  решение пользователя. В sandbox unit указывает на debug-бинарь worktree; для постоянной
  работы нужен установленный `codync-host` и включение уже из него.
- **Другие клиенты.** Экран сделан только для desktop: iOS/Android/TERM не тронуты, потому
  что это прототип одной машины; для телефона нужен отдельный read-only срез и решение о
  правах устройства.
- **Безопасность.** Методы консоли локальные: они показывают командные строки и каталоги и
  запускают терминалы. Телефону их не отдаём. Секретов в коде, логах и коммитах нет.
- **Версия.** Бампа версии нет: ветка не предназначена для merge в `main` как релиз.

## Этап 2: Android-клиент на C++ через Tailscale

Оценка и предлагаемый план:

1. **Транспорт.** `codync-host` слушает `0.0.0.0:19222`, но bearer-токен принимает только с
   loopback. Через tailnet напрямую `POST /api` не пройдёт. Варианты:
   - **рекомендуемый:** реализовать в C++ клиентскую сторону `/channel` — WebSocket + тот же
     E2E-протокол (X25519, HKDF, ChaCha20-Poly1305), который уже используют iPhone/Android.
     Tailscale даёт сетевую достижимость, но аутентификация остаётся устройством Codync;
   - Tailscale Serve перед хостом: проксирует на loopback, и хост видит локального клиента;
     тогда достаточно HTTPS + bearer, но появляется доверие к заголовкам/прокси;
   - отдельный `--bind`/scope для tailnet — менять модель безопасности не стоит.
2. **Крипто и ключи.** Приватный ключ устройства — в Android Keystore: Keystore не умеет
   X25519, поэтому ключ Codync шифруется AES-GCM ключом из Keystore (StrongBox, где есть), а
   в памяти живёт расшифрованным только на время сессии. Пароли не в коде и не в логах.
3. **UI-стек.** Для C++ на Android разумны Qt 6 Quick (готовые ListView, текстовый ввод,
   IME, accessibility, WebSocket/HTTP, LGPL-динамическая линковка) либо SDL2+Dear ImGui
   (легче, но слабый мобильный ввод и доступность). Для чата/списка агентов рекомендую
   Qt Quick; прототип можно собрать на ImGui, если важна минимальная зависимость.
4. **Минимальный объём этапа 2.** Экран «Агенты/Процессы/Задачи pi» read-only + запуск
   терминала на компьютере через новый device-метод с отдельным scope; запись (старт/стоп)
   — только после явного разрешения на компьютере, как сейчас устроены approval-карточки.
5. **Что переиспользовать.** `apps/android/core` (Kotlin) уже содержит модели, крипто и
   транспорт; на первом шаге C++ UI можно поднять через JNI к этому core, а затем перенести
   протокол в C++ (libsodium/OpenSSL + IXWebSocket/nlohmann). Это снижает риск повторной
   реализации E2E.
6. **Сроки.** Каркас Qt + JNI-мост + read-only список агентов/процессов — 1–2 недели;
   полноценный C++ транспорт и Keystore-обвязка — ещё 2–4 недели; запись/approval — плюс
   неделя. Точная оценка зависит от того, делаем ли JNI-гибрид или сразу чистый C++.

## Файлы

- Код: `host/src/console/`, `host/src/api/console.rs`,
  `apps/desktop/src/renderer/views/console/`.
- Документация: `docs/guides/agent-console.md`, этот отчёт.
- E2E: `apps/desktop/e2e/console.spec.ts`.
- Скриншоты: `docs/prototype/screenshots/`.
