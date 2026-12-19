# nowplaying
![nowplaying preview](assets/preview.png)


Лёгкий локальный оверлей **«Что сейчас играет»** для OBS Studio на **Rust** + **MPRIS (`playerctl`)**. Без Python и без вмешательства в PipeWire/PulseAudio.

## Возможности
- Минималистичная тёмная капсула с обложкой, названием трека, таймкодом и кнопками управления (`prev` / `play-pause` / `next`)
- Отдельный визуальный виджет-волна рядом
- Локальный кэш обложек в `~/.cache/nowplaying-covers`
- Низкое потребление ресурсов (один бинарник на `tiny_http`)
- Автозапуск через пользовательский `systemd`

## Зависимости
- `cargo` / Rust toolchain
- `playerctl`
- `curl` (для скачивания обложек)

```bash
sudo pacman -S --needed playerctl curl rust
```

## Сборка и запуск
```bash
git clone [https://github.com/Aidzyki/nowplaying.git](https://github.com/Aidzyki/nowplaying.git) ~/project/nowplaying
cd ~/project/nowplaying
cargo build --release
./target/release/nowplaying
```

## Автозапуск (systemd)
```bash
mkdir -p ~/.config/systemd/user
cp ~/project/nowplaying/nowplaying.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now nowplaying.service
```

## Настройка в OBS Studio
1. Добавь **Источник браузера**.
2. **URL:** `http://127.0.0.1:8765`
3. **Ширина:** `820`, **Высота:** `96`

## Лицензия
[MIT](LICENSE)

## Автозапуск (systemd)
```bash
mkdir -p ~/.config/systemd/user
cp ~/project/nowplaying/nowplaying.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now nowplaying.service
```

## Настройка в OBS Studio
1. Добавь **Источник браузера**.
2. **URL:** `http://127.0.0.1:8765`
3. **Ширина:** `820`, **Высота:** `96`

## Лицензия
[MIT](LICENSE)
