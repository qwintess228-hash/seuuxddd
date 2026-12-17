# seuuxd launcher

Современный Minecraft-лаунчер на Rust + Tauri v2 + Vue 3 + Tailwind CSS.

## Возможности

- Собственный Titlebar и темы Light / Dark / OLED.
- Профили сборок с индивидуальной памятью, Java и JVM-аргументами.
- Загрузка версий Mojang, клиента, библиотек и assets с проверкой SHA-1.
- Изолированные папки сборок и общий `shared_store`.
- Автоопределение Java и установка Eclipse Temurin через Adoptium.
- Запуск Minecraft с живой консолью stdout/stderr.
- Smart Crash Doctor: анализ latest.log и crash-reports по базе правил.
- Поиск и установка модов с Modrinth вместе с обязательными зависимостями.
- Оффлайн-аккаунты.
- Интерактивный 3D-скин skinview3d с анимациями, HD-скинами и плащами.
- Видеообои MP4/WEBM с blur, brightness и громкостью.
- Canvas-частицы: снег, искры и нейросеть за курсором.
- Live Custom CSS через CodeMirror и темы `.ltheme`.
- UI SFX на Web Audio API без внешних файлов.
- Установка Fabric и Quilt через официальные Meta API.
- Установка Forge и NeoForge через headless-installer с `--installClient`.
- Поддержка `inheritsFrom` при сборке аргументов запуска.
- Microsoft OAuth2 Device Code Flow с Xbox Live / XSTS / Minecraft Services.
- Автоматическое обновление refresh_token.
- Ely.by и сторонние Yggdrasil-серверы через authlib-injector.
- Оффлайн-аккаунты с локальным PNG-скином для 3D-виджета.
- Быстрый вход на сервер через `--server` и `--port`.

## Запуск

```bash
npm install
npm run tauri dev
```

## Сборка

```bash
npm run tauri build
```

GitHub Actions собирает NSIS/MSI-установщики и portable ZIP по тегу `v*`.

## Структура

- `src/` — Vue 3 интерфейс и Tailwind.
- `src-tauri/src/manifest.rs` — манифест Mojang и правила ОС.
- `src-tauri/src/downloader.rs` — потоковая загрузка и SHA-1.
- `src-tauri/src/launch.rs` — установка версии, classpath, natives и запуск.
- `src-tauri/src/java.rs` — поиск и установка JDK.
- `src-tauri/src/crash.rs` — анализатор вылетов.
- `src-tauri/src/modrinth.rs` — интеграция с Modrinth.
- `src-tauri/src/commands.rs` — Tauri Commands.
