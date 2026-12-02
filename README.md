# Комерсант / Komersant

[![checks](https://github.com/mykhailokulakov/komersant-ua-remaster/actions/workflows/checks.yml/badge.svg)](https://github.com/mykhailokulakov/komersant-ua-remaster/actions/workflows/checks.yml)

[Українська](#українська) · [English](#english)

![Головний екран гри / The game's main screen](docs/screenshot.png)

## Українська

Ремастер «Комерсанта», економічної стратегії для DOS, створеної в Києві 1991 року. Автор оригіналу В. А. Харченко, видавець Rada Ltd. Ремастер зроблено з ностальгії, щоб зберегти класику українського геймдеву. Гру повністю перекладено українською, і вона працює в сучасному терміналі. Правила, числа й випадковість відтворено вірно, крім змін, описаних у [`spec/departures.md`](spec/departures.md).

Стан: у гру можна грати повністю; звірка з оригіналом триває.

### Встановлення й запуск

Потрібні [Rust](https://rustup.rs) (rustup сам встановить потрібну версію) і термінал з UTF-8, кольорами та шрифтом із символами рамок і тіней (░▒▓), щонайменше 80 × 25. Перевірено на macOS; Linux і Windows заплановано.

```sh
git clone https://github.com/mykhailokulakov/komersant-ua-remaster
cd komersant-ua-remaster
cargo run -p komersant
```

### Як грати

Мета: заробити якомога більше за роки гри й не збанкрутувати.

| Клавіша | Дія |
|---|---|
| 1 / F1 | Банк |
| 2 / F2 | Ринок |
| 3 / F3 | Біржа |
| 4 / F4 | Власність |
| 8 / F8 | Рекорди |
| 9 / F9 | Секретар |
| 0 / F10 | Пауза |
| Tab | Швидкість |
| Del | Звук |
| Esc | Вихід |

### Для тестувальників

`KOMERSANT_SEED=1A2B` задає зерно випадковості, а `KOMERSANT_DEBUG=1` (або `--debug`) пише журнал гри. Відтворити журнал: `cargo run -p komersant -- --replay <файл>`. Знайшли помилку? Створіть [issue](https://github.com/mykhailokulakov/komersant-ua-remaster/issues) і додайте журнал.

### Автори

- Оригінал: В. А. Харченко, Rada Ltd., Київ, 1991.
- Ремастер і переклад: Михайло Кулаков, 2026, [github.com/mykhailokulakov](https://github.com/mykhailokulakov).

### Ліцензія

Код і переклад ремастера поширюються за ліцензією [MIT](LICENSE). Файли оригінальної гри в теці `original/` належать Rada Ltd. і під цю ліцензію не підпадають.

## English

A remaster of «Комерсант», an economic strategy game for DOS made in Kyiv in 1991. The original was written by V. A. Kharchenko and published by Rada Ltd. The remaster was made out of nostalgia, to preserve a Ukrainian game from 1991. It is fully translated into Ukrainian and runs in a modern terminal. The game's rules, numbers and randomness follow the original faithfully, except for the changes listed in [`spec/departures.md`](spec/departures.md).

Status: fully playable; checking against the original is ongoing.

### Install and run

You need [Rust](https://rustup.rs) (rustup installs the right version itself) and a terminal with UTF-8, colours and a font with box and shade characters (░▒▓), at least 80 × 25. Tested on macOS; Linux and Windows are planned.

```sh
git clone https://github.com/mykhailokulakov/komersant-ua-remaster
cd komersant-ua-remaster
cargo run -p komersant
```

### How to play

The goal: make as much money as you can over the years without going bankrupt.

| Key | Action |
|---|---|
| 1 / F1 | Bank |
| 2 / F2 | Market |
| 3 / F3 | Exchange |
| 4 / F4 | Property |
| 8 / F8 | High scores |
| 9 / F9 | Secretary |
| 0 / F10 | Pause |
| Tab | Speed |
| Del | Sound |
| Esc | Quit |

### For testers

`KOMERSANT_SEED=1A2B` sets the random seed, and `KOMERSANT_DEBUG=1` (or `--debug`) writes a game log. To replay a log: `cargo run -p komersant -- --replay <file>`. Found a bug? Open an [issue](https://github.com/mykhailokulakov/komersant-ua-remaster/issues) and attach the log.

### Credits

- Original game: V. A. Kharchenko, Rada Ltd., Kyiv, 1991.
- Remaster and translation: Mykhailo Kulakov, 2026, [github.com/mykhailokulakov](https://github.com/mykhailokulakov).

### Licence

The remaster's code and translation are released under the [MIT licence](LICENSE). The original game's files in `original/` belong to Rada Ltd. and are not covered by it.
