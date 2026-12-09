# Комерсант / Komersant

[![checks](https://github.com/mykhailokulakov/komersant-ua-remaster/actions/workflows/checks.yml/badge.svg)](https://github.com/mykhailokulakov/komersant-ua-remaster/actions/workflows/checks.yml)

[Українська](#українська) · [English](#english)

![Головний екран гри / The game's main screen](docs/screenshot.png)

## Українська

Ремастер «Комерсанта», економічної стратегії для DOS, створеної в Києві 1991 року. Автор оригіналу В. А. Харченко, видавець Rada Ltd. Ремастер зроблено з ностальгії, щоб зберегти класику українського геймдеву. Гру повністю перекладено українською, і вона працює в сучасному терміналі. Правила, числа й випадковість відтворено вірно, крім кількох свідомих змін.

Стан: у гру можна грати повністю, і її звірено з оригіналом.

### Встановлення й запуск

Потрібні [Rust](https://rustup.rs) (rustup сам встановить потрібну версію) і термінал з UTF-8, кольорами та шрифтом із символами рамок і тіней (░▒▓), щонайменше 80 × 25. Перевірено на macOS і Linux (Ubuntu 24.04); Windows заплановано.

На Linux (Ubuntu чи Debian) спершу встановіть git, curl, засоби збирання й звукову бібліотеку ALSA:

```sh
sudo apt install git curl build-essential pkg-config libasound2-dev
```

```sh
git clone https://github.com/mykhailokulakov/komersant-ua-remaster
cd komersant-ua-remaster
cargo run -p komersant
```

Гра зберігає рекорди в теці користувача: `~/Library/Application Support/komersant` на macOS, `~/.local/share/komersant` на Linux (або `$XDG_DATA_HOME/komersant`). Іншу теку задає `KOMERSANT_DATA_DIR`. Якщо ваші старі файли рекордів (`COMERSnn.TXT`, `COMERSnn.REC`) лежать у теці, звідки ви запускаєте гру, перенесіть їх туди або запускайте з `KOMERSANT_DATA_DIR=.`.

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

Код і переклад ремастера поширюються за ліцензією [MIT](LICENSE). Файли оригінальної гри належать Rada Ltd. і під цю ліцензію не підпадають: це музика й таблиці рекордів у теці `data/rada-1991/`, стартова картинка `spec/catalogue/img_0ab6_205b.bin` та всі інші файли оригіналу. Ремастер не містить коду оригінальної гри.

## English

A remaster of «Комерсант», an economic strategy game for DOS made in Kyiv in 1991. The original was written by V. A. Kharchenko and published by Rada Ltd. The remaster was made out of nostalgia, to preserve a Ukrainian game from 1991. It is fully translated into Ukrainian and runs in a modern terminal. The game's rules, numbers and randomness follow the original faithfully, except for a few deliberate changes.

Status: fully playable, and checked against the original.

### Install and run

You need [Rust](https://rustup.rs) (rustup installs the right version itself) and a terminal with UTF-8, colours and a font with box and shade characters (░▒▓), at least 80 × 25. Tested on macOS and Linux (Ubuntu 24.04); Windows is planned.

On Linux (Ubuntu or Debian), first install git, curl, the build tools and the ALSA sound library:

```sh
sudo apt install git curl build-essential pkg-config libasound2-dev
```

```sh
git clone https://github.com/mykhailokulakov/komersant-ua-remaster
cd komersant-ua-remaster
cargo run -p komersant
```

The game keeps its high scores in the per-user data folder: `~/Library/Application Support/komersant` on macOS, `~/.local/share/komersant` on Linux (or `$XDG_DATA_HOME/komersant`). `KOMERSANT_DATA_DIR` sets another folder. If your old score files (`COMERSnn.TXT`, `COMERSnn.REC`) are in the folder you run the game from, move them there, or run with `KOMERSANT_DATA_DIR=.`.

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

The remaster's code and translation are released under the [MIT licence](LICENSE). The original game's files belong to Rada Ltd. and are not covered by it: the music and the score tables in `data/rada-1991/`, the title picture `spec/catalogue/img_0ab6_205b.bin`, and every other file of the original. The remaster contains no code of the original game.
