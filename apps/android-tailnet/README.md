# Codync Tailnet

Минимальный Android-клиент Codync для личного компьютера в Tailscale: Kotlin/Compose
для экранов и системной части, C++ для всей связи с `codync-host` (HTTP, SSE, JSON,
JNI). Облако, аккаунт и магазины приложений не нужны.

Это отдельное приложение (`com.zerospirit79.codync.tailnet`), а не замена
`apps/android`: существующий официальный клиент использует E2E-канал `/channel` и
pairing, а здесь — локальный API хоста и токен.

## Что уже работает

- Экран подключения: адрес в tailnet, порт, токен; токен лежит в Android Keystore
  (AES/GCM, ключ не покидает Keystore), адрес — в обычных настройках.
- Список ботов: приходит событиями `bot` из SSE (у хоста нет метода `bots`).
- Чат: история через `history`, отправка через `send`, остановка через `stop`,
  живые ответы и частичные ответы агента через `entry`-события, отметка прочтения
  через `markRead`.
- C++-ядро: HTTP/1.1 (включая chunked), SSE с catch-up и `resync`, переподключение
  с backoff, JSON через nlohmann, JNI-обёртка, CMake.
- Foreground service держит поток в фоне; `ConnectivityManager` будит
  переподключение, когда Tailscale снова появился.

## Как устроен протокол (что выяснилось)

Локальный API хоста:

- `POST /api/<method>` с `Authorization: Bearer <токен из ~/.codync/token>`,
  тело и ответ — JSON.
- `GET /events?since=<rev>&client=android` — Server-Sent Events: сначала catch-up
  (`hello` с `rev` и `catchUp`, затем `bot`, `entry`, `icons`), потом live.
  Keep-alive — комментарий раз в 15 секунд. При отставании сервер присылает
  `{"type":"resync"}`, и клиент начинает с `since=0`.
- Входящие сообщения — это не WebSocket, а именно SSE. WebSocket `/channel?v=1` —
  отдельный E2E-канал официальных телефонов (pairing, X25519/Ed25519,
  ChaCha20-Poly1305), здесь он не используется.

Минимальный набор методов для MVP:

| Метод | Тело | Что даёт |
| --- | --- | --- |
| `hello` | `{}` | имя компьютера, версия, `rev`, `minApp` |
| `history` | `{"botId","limit"}` | последние записи чата |
| `send` | `{"botId","text","clientNonce"}` | отправка; ответ содержит `entry` |
| `stop` | `{"botId"}` | остановить текущий ход |
| `markRead` | `{"botId"}` | снять непрочитанное |

Список ботов и их состояние (`idle`, `working`, `needsInput`, `error`, `activity`,
`unread`, `lastMessage`, `lastAt`) приходят в событиях `bot`; отдельного метода
`bots` в этой версии хоста нет.

### Почему нужен мост

`codync-host` проверяет токен только от loopback-пира
(`api::http::authorized`: `is_loopback(peer.ip()) && token`). С tailnet-адреса
`100.x.y.z` тот же токен получает `401 invalid token`. Поэтому в комплекте есть
`tools/tailnet-bridge.py`: он слушает адрес этого компьютера в tailnet и переливает
байты в `127.0.0.1:19222`, где хост видит loopback. Порт наружу (LAN) не открывается:
по умолчанию мост берёт адрес `100.x` из `tailscale ip -4`. Это не меняет `codync-host` и не
трогает `~/.codync`.

Мост — ещё и фильтр методов: наружу проходят только `GET /events`, `GET /health`,
`POST /api/hello`, `history`, `send`, `stop`, `markRead`. Локальные методы хоста
(`computerCall`, консоль, обновления, ключи) с tailnet недоступны даже с токеном.

Альтернатива без моста — `tailscale serve` (нужен `sudo` один раз:
`sudo tailscale set --operator=$USER`, затем
`tailscale serve --bg --http=8080 http://127.0.0.1:19222`). Тогда клиент идёт на
`http://100.x.y.z:8080`.

## Сборка

Нужны JDK 21, Android SDK 37, Build Tools 37, NDK 29.0.14206865, CMake 3.22.1.
Всё ставится в пользовательский каталог, без sudo:

```sh
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_SDK_ROOT=$ANDROID_HOME
export JAVA_HOME=/usr/lib/jvm/java
yes | $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager \
  "platforms;android-37.0" "build-tools;37.0.0" "ndk;29.0.14206865" "cmake;3.22.1"
```

`local.properties` с `sdk.dir=...` (файл в `.gitignore`). Сборка:

```sh
cd apps/android-tailnet
./gradlew :app:testDebugUnitTest :app:assembleDebug
```

APK: `app/build/outputs/apk/debug/app-debug.apk`.

## Подписанная release-сборка

Ключ подписи и пароли лежат вне репозитория: `~/.codync-android-keystore/codync-tailnet.jks`
и `keystore.properties` рядом с ним (оба с правами 600). Gradle берёт путь к
`keystore.properties` из переменной `CODYNC_KEYSTORE_PROPERTIES` или из ключа
`codync.keystore.properties` в `local.properties`, иначе использует путь по
умолчанию выше. Если файла нет, release-сборка собирается без подписи и пишет об
этом предупреждение.

```sh
./gradlew :app:assembleRelease

# подпись и сертификат
$HOME/Android/Sdk/build-tools/37.0.0/apksigner verify --print-certs \
  app/build/outputs/apk/release/app-release.apk
```

APK: `app/build/outputs/apk/release/app-release.apk`. Установка поверх прежней
версии: `adb install -r app/build/outputs/apk/release/app-release.apk`.

Keystore — единственная копия ключа: без него новые версии не установятся поверх
уже стоящих (Android отвергнет подпись) и приложение придётся удалять. Сохраните
`.jks` и пароль в надёжном месте; в git они не попадают (`.gitignore`). Если файл
`keystore.properties` отсутствует, его можно восстановить вручную:

```properties
storeFile=/home/<user>/.codync-android-keystore/codync-tailnet.jks
storeType=PKCS12
storePassword=<пароль>
keyAlias=codync-tailnet
keyPassword=<пароль>
```

C++-ядро отдельно от Android собирается и проверяется на Linux (нужен любой
C++20-компилятор; в этом окружении использовался переносимый Zig):

```sh
cd apps/android-tailnet
cmake -S app/src/main/cpp -B /tmp/codync-native
cmake --build /tmp/codync-native
/tmp/codync-native/codync_core_test --host 127.0.0.1 --port 19222 \
  --token-file ~/.codync/token --seconds 5
```

Тест только читает: `hello`, поток событий и `history`. Ничего в чаты не пишет.

## Установка на телефон

1. Включите на телефоне Tailscale и убедитесь, что он в одном tailnet с компьютером.
2. На компьютере запустите хост и мост:

   ```sh
   codync-host serve --port 19222          # если ещё не запущен
   python3 apps/android-tailnet/tools/tailnet-bridge.py
   # слушает адрес этого компьютера в tailnet (tailscale ip -4), порт 19223;
   # свой адрес можно задать явно: --listen 100.x.y.z:19223
   ```

3. Поставьте APK:

   ```sh
   adb install -r -d apps/android-tailnet/app/build/outputs/apk/debug/app-debug.apk
   ```

   Без adb: скопируйте APK на телефон (например,
   `python3 -m http.server 8000` на компьютере и откройте
   `http://100.x.y.z:8000/app-debug.apk` в браузере телефона), разрешите установку
   из этого источника и откройте файл.

4. В приложении: адрес компьютера `100.x.y.z`, порт `19223`, токен из
   `cat ~/.codync/token`. Нажмите «Подключиться».

Токен нигде не логируется и не показывается после сохранения. Мост не добавляет
аутентификации: токен по-прежнему обязателен, а фильтр методов не пускает наружу
local-only вызовы. Но любой, у кого есть токен и доступ в tailnet, может читать и
писать чаты через мост. Ограничивайте доступ ACL в Tailscale и держите токен в
секрете. Трафик шифрует WireGuard; TLS в MVP нет.

## Что проверено и что нет

Проверено:

- C++-ядро на Linux против живого хоста: `hello`, SSE catch-up (936 событий,
  8 ботов), `history`; отдельно — обрыв и повторное подключение.
- JNI целиком: Linux-сборка `libcodync_tailnet.so` + Java-класс с теми же native
  методами; `hello`, 946 событий, 11 bot-событий, колбэки `onEvent`/`onState`.
- 9 JVM-тестов Kotlin: разбор событий, склейка сообщений, `resync`, разбор адреса.
- `assembleDebug`, `lintDebug`; в APK лежат `arm64-v8a` и `x86_64`, обе .so
  выровнены на 16 КБ.
- Путь через мост с tailnet-адреса `100.77.151.34:19223`: `hello` 200, `events`
  200, `computerCall` 403.

Не проверено:

- Живой запуск на телефоне и на эмуляторе: эмулятор в этом окружении не
  установлен, телефон `i2501` был offline.
- Keystore, foreground service и переподключение после реального обрыва Tailscale —
  только сборка и code review, без прогона на устройстве.
- UI-поток целиком (ввод, IME, прокрутка) на реальном экране.
- Долгая работа моста (дни), systemd-юнит для него не добавлен.

## Что осталось за MVP

- Поддержка официального E2E-канала `/channel` (pairing и crypto) вместо моста и
  токена; тогда клиент сможет работать как остальные приложения Codync.
- TLS, если понадобится `https://` (сейчас только `http://`).
- Вложения, карточки инструментов и разрешений, группы, несколько компьютеров,
  push, локализация (интерфейс пока русский).
- Автоматический запуск моста как пользовательского сервиса.

## Сторонний код

`app/src/main/cpp/third_party/nlohmann/json.hpp` — nlohmann/json 3.12.0, MIT.
См. `THIRD_PARTY.md`.
