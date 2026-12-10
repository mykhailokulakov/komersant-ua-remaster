# Комерсант / Komersant

[![checks](https://github.com/mykhailokulakov/komersant-ua-remaster/actions/workflows/checks.yml/badge.svg)](https://github.com/mykhailokulakov/komersant-ua-remaster/actions/workflows/checks.yml)

[Українська](#українська) · [English](#english)

![Головний екран гри / The game's main screen](docs/screenshot.png)

## Українська

Ремастер «Комерсанта», економічної стратегії для DOS, створеної в Києві 1991 року. Автор оригіналу В. А. Харченко, видавець Rada Ltd. Ремастер зроблено з ностальгії, щоб зберегти класику українського геймдеву. Гру повністю перекладено українською, і вона працює в сучасному терміналі. Правила, числа й випадковість відтворено вірно, крім кількох свідомих змін.

Стан: у гру можна грати повністю, і її звірено з оригіналом.

### Завантажити й грати

Нічого збирати не треба.

1. Відкрийте [сторінку останнього випуску](https://github.com/mykhailokulakov/komersant-ua-remaster/releases/latest) і завантажте файл для своєї системи:
   - Mac (Intel чи Apple silicon): `komersant-<версія>-macos.zip`;
   - Linux (x86_64): `komersant-<версія>-linux-x86_64.tar.gz`;
   - Windows (x86_64): `komersant-<версія>-windows-x86_64.zip`.
2. Розпакуйте завантажений архів: з'явиться тека «Komersant». Safari на Mac розпаковує архів сам. На Linux розпакуйте його у файловому менеджері або командою `tar -xzf komersant-<версія>-linux-x86_64.tar.gz`. На Windows клацніть архів правою кнопкою, виберіть «Extract All» і запускайте гру з розпакованої теки «Komersant», а не з вікна архіву.
3. **Mac:** двічі клацніть `Komersant.command`. Програма не має підпису Apple, тому першого разу macOS її не відкриє: з'явиться вікно «"Komersant.command" Not Opened» (назва з англійської macOS). Натисніть у ньому «Готово» ("Done"). Потім виберіть меню Apple > «Системні параметри» > «Приватність і безпека», знайдіть унизу повідомлення про `Komersant.command` і натисніть «Все одно відкрити» ("Open Anyway"). Кнопка буде там приблизно годину після спроби відкрити файл. Далі з'явиться вікно «Open "Komersant.command"?» (назва з англійської macOS): у ньому теж натисніть «Все одно відкрити» ("Open Anyway"). macOS може ще попросити пароль або Touch ID. Після цього гра відкриватиметься звичайним подвійним клацанням.
4. **Linux:** двічі клацніть `komersant.sh` у теці «Komersant». Якщо файл відкрився як текст, клацніть його правою кнопкою й виберіть «Запустити як програму». Якщо такого пункту немає, увімкніть у властивостях файлу «Дозволити виконання як програми». Грі потрібна звукова бібліотека ALSA, і зазвичай вона вже є в системі. Якщо гра не запускається, на Ubuntu чи Debian встановіть бібліотеку: `sudo apt install libasound2t64`, а на старіших випусках `sudo apt install libasound2`.
5. **Windows:** двічі клацніть `Komersant.bat` у теці «Komersant». Windows може показати вікно «Open File - Security Warning» (назва з англійської Windows) з питанням «Do you want to open this file?»: натисніть у ньому «Open». Якщо не хочете, щоб Windows питала щоразу, зніміть позначку «Always ask before opening this file», перед тим як натиснути «Open».
6. Гра відкриється у вікні терміналу розміром 80 × 25. Якщо вікно замале, розтягніть його й запустіть гру знову. На Windows вікно консолі може бути більшим за зображення гри 80 × 25, тоді гра займає лише лівий верхній кут. Рекорди зберігаються самі.

Перевірити завантаження можна за файлом `SHA256SUMS` на тій самій сторінці.

### Встановлення з вихідного коду

Потрібні [Rust](https://rustup.rs) (rustup сам встановить потрібну версію) і термінал з UTF-8, кольорами та шрифтом із символами рамок і тіней (░▒▓), щонайменше 80 × 25. Перевірено на macOS і Linux (Ubuntu 24.04). На Windows гра збирається й проходить автоматичні перевірки, а завантаження з випуску перевірено вручну.

На Linux (Ubuntu чи Debian) спершу встановіть git, curl, засоби збирання й звукову бібліотеку ALSA:

```sh
sudo apt install git curl build-essential pkg-config libasound2-dev
```

```sh
git clone https://github.com/mykhailokulakov/komersant-ua-remaster
cd komersant-ua-remaster
cargo run -p komersant
```

Гра зберігає рекорди в теці користувача: `~/Library/Application Support/komersant` на macOS, `~/.local/share/komersant` на Linux (або `$XDG_DATA_HOME/komersant`), `%APPDATA%\komersant` на Windows. Іншу теку задає `KOMERSANT_DATA_DIR`. Якщо ваші старі файли рекордів (`COMERSnn.TXT`, `COMERSnn.REC`) лежать у теці, звідки ви запускаєте гру, перенесіть їх туди або запускайте з `KOMERSANT_DATA_DIR=.` (у PowerShell: `$env:KOMERSANT_DATA_DIR="."`).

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

A remaster of «Комерсант», an economic strategy game for DOS made in Kyiv in 1991. The original was written by V. A. Kharchenko and published by Rada Ltd. The remaster was made out of nostalgia, to preserve a classic of Ukrainian game-making. It is fully translated into Ukrainian and runs in a modern terminal. The game's rules, numbers and randomness follow the original faithfully, except for a few deliberate changes.

Status: fully playable, and checked against the original.

### Download and play

You don't need to build anything.

1. Open the [latest release page](https://github.com/mykhailokulakov/komersant-ua-remaster/releases/latest) and download the file for your system:
   - Mac (Intel or Apple silicon): `komersant-<version>-macos.zip`;
   - Linux (x86_64): `komersant-<version>-linux-x86_64.tar.gz`;
   - Windows (x86_64): `komersant-<version>-windows-x86_64.zip`.
2. Unpack the downloaded archive to get a «Komersant» folder. Safari on a Mac unpacks it for you. On Linux, unpack it in your file manager or with `tar -xzf komersant-<version>-linux-x86_64.tar.gz`. On Windows, right-click the archive, choose "Extract All", and start the game from the extracted «Komersant» folder, not from the archive's window.
3. **Mac:** double-click `Komersant.command`. The program is not signed with Apple, so the first time macOS will not open it: a window says "Komersant.command" Not Opened. Click "Done" in it. Then choose Apple menu > System Settings > Privacy & Security, find the message about `Komersant.command` near the bottom, and click "Open Anyway". The button stays there for about an hour after you try to open the file. A window then asks Open "Komersant.command"?: click "Open Anyway" in it as well. macOS may also ask for your password or Touch ID. After that the game opens with a plain double-click.
4. **Linux:** double-click `komersant.sh` in the «Komersant» folder. If it opens as text, right-click it and choose "Run as a Program". If there is no such item, allow it to run as a program in the file's properties. The game needs the ALSA sound library, and it is usually already on the system. If the game does not start, on Ubuntu or Debian install the library: `sudo apt install libasound2t64`, or on older releases `sudo apt install libasound2`.
5. **Windows:** double-click `Komersant.bat` in the «Komersant» folder. Windows may show a window titled "Open File - Security Warning" that asks "Do you want to open this file?": click "Open" in it. If you don't want Windows to ask every time, untick "Always ask before opening this file" before you click "Open".
6. The game opens in an 80 × 25 terminal window. If the window is too small, make it larger and start the game again. On Windows the console window can be bigger than the game's 80 × 25 picture, so the game fills only its top-left corner. High scores are saved automatically.

You can check a download against the `SHA256SUMS` file on the same page.

### Install from source

You need [Rust](https://rustup.rs) (rustup installs the right version itself) and a terminal with UTF-8, colours and a font with box and shade characters (░▒▓), at least 80 × 25. Tested on macOS and Linux (Ubuntu 24.04). On Windows the game builds and passes the automated checks, and the release download has been tried by hand.

On Linux (Ubuntu or Debian), first install git, curl, the build tools and the ALSA sound library:

```sh
sudo apt install git curl build-essential pkg-config libasound2-dev
```

```sh
git clone https://github.com/mykhailokulakov/komersant-ua-remaster
cd komersant-ua-remaster
cargo run -p komersant
```

The game keeps its high scores in the per-user data folder: `~/Library/Application Support/komersant` on macOS, `~/.local/share/komersant` on Linux (or `$XDG_DATA_HOME/komersant`), `%APPDATA%\komersant` on Windows. `KOMERSANT_DATA_DIR` sets another folder. If your old score files (`COMERSnn.TXT`, `COMERSnn.REC`) are in the folder you run the game from, move them there, or run with `KOMERSANT_DATA_DIR=.` (in PowerShell, `$env:KOMERSANT_DATA_DIR="."`).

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
