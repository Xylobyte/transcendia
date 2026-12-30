<h1 align="center">
   <br>
      <a href="/icons/icon.png"><img src="/icons/128x128@2x.png" alt="Transcendia logo" width="200"></a>
   <br>
      Transcendia
   <br>
</h1>

<div align="center">
   <a href="https://github.com/Xylobyte/transcendia/commits/main">
      <img src="https://img.shields.io/github/last-commit/Xylobyte/transcendia/dev">
   </a>
   <a href="https://github.com/Xylobyte/transcendia/issues">
      <img src="https://img.shields.io/github/issues/Xylobyte/transcendia">
   </a>
   <a href="LICENSE.txt">
      <img src="https://img.shields.io/github/license/Xylobyte/transcendia">
   </a>
   <a href="https://github.com/Xylobyte/transcendia/releases">
      <img src="https://img.shields.io/github/v/release/Xylobyte/transcendia?include_prereleases">
   </a>
   <img src="https://img.shields.io/badge/code-human--written-2ea44f">
</div>

<div>&nbsp;</div>

> Real-time screen translation for **games**, **videos**, **subtitles**, **and more**

![Transcendia Demo](/screenshots/overlay_image.png)

Transcendia is a lightweight, privacy-focused desktop application that provides instant translation of any text visible
on your screen. Simply open the app, and watch translations appear in real-time through an always-on-top overlay.

## Features

### Core Functionality

- **Real-time OCR Translation**: Automatically detects and translates text from any screen
- **Multi-Monitor Support**: Works seamlessly across multiple monitors
- **Customizable Capture Regions**: Select any rectangular area of your screen to monitor
- **Local translation**: Even the translation is done locally, without sending any data to the internet

### Customization Options

- **Text Styling**: Customize font and background color
- **Multi-Language Support**: Translate to 37 languages including major European and Asian languages
- **Always visible overlay**: translated text appears as a floating overlay and clicks can pass through it

### Performance

- **Optimized OCR Engine**: Uses ONNX Runtime for fast and accurate text recognition
- **Minimal Resource Usage**: Efficient background processing
- **Smart Text Detection**: Only processes changed text
- **CPU only**: Your GPU is fully free for your games

The app typically uses ~1GB of RAM and up to ~40% of your CPU, so it runs smoothly even while gaming.

I'm working on even more optimizations and functionalities for the next releases!

## Installation

### macOS

**Download Pre-built Binary**

1. Visit the [Releases](https://github.com/Xylobyte/transcendia/releases) page
2. Download `transcendia_1.0.0-beta.2_aarch64.dmg`
3. Open the DMG file and drag Transcendia to your Applications folder
4. Launch from Applications (you may need to allow the app in System Preferences > Security & Privacy)

**System Requirements:**

- Apple Silicon (M-Chip) with macOS 10.13 or newer
- ~1GB free disk space

### Windows (First version, it might be buggy)

**Download Pre-built Binary**

1. Visit the [Releases](https://github.com/Xylobyte/transcendia/releases) page
2. Download `transcendia_1.0.0-beta.2_x64-setup.exe`
3. Open the installer and follow the prompts

**System Requirements:**

- Windows 10 or newer with X64 architecture
- ~1GB free disk space

## Usage

When the app is launched for the first time, the source language is English and the target is French.

You can change this from the tray icon on the top bar on macOS or in the system tray on Windows. Right-click on it and
select Configuration.

## Configuration Options

| Setting                                | Description                                            | Options                                           |
|----------------------------------------|--------------------------------------------------------|---------------------------------------------------|
| **Source Language**                    | Language to translate from                             | 37 languages (European and Asian)                 |
| **Target Language**                    | Language to translate text into                        | 37 languages (European and Asian)                 |
| **Monitor**                            | Which monitor to capture from                          | All available monitors                            |
| **Translate the entire screen**        | Translate the entire screen or only a region           | Optional custom rectangular selection if disabled |
| **Text Color**                         | Color of translated text                               | RGBA color picker                                 |
| **Text background color**              | Color of text background                               | RGBA color picker                                 |
| **Show translations per second (tps)** | Display the number of translations per second          | Check box                                         |
| **Resolution multiplier**              | Scale up or down the captured region before processing | A value between 0.2 and 2.0 (default: 1.0)        |

## Privacy & Security

- **Secure Translation**: Uses fully local translation model
- **Screen Permissions**: Only captures the specific region or screen you select
- **Local OCR**: Text recognition is performed locally using optimized AI models
- **No Data Storage**: No screenshots or text content is permanently stored
- **Open Source**: Full source code available here 😄

## Building from Source

### Prerequisites

- **Devbox** - [Install Devbox](https://www.jetify.com/docs/docs/devbox/installing-devbox)

### Build Steps

1. **Clone the repository**
    ```bash
    git clone https://github.com/Xylobyte/transcendia.git
    cd transcendia
    ```

2. **Start the shell**
    ```bash
    devbox shell
    ```

3. **Run for development**
    ```bash
    cargo run
    ```

3. **Build a bundle** (`.app` and `.dmg`)
    ```bash
    cargo packager --release
    ```

The built application will be available in `dist/`.

## Contributing

Please read the [CONTRIBUTING.md](CONTRIBUTING.md) before the [Getting Started](#getting-started).

Contributions are welcome! Please feel free to submit a Pull Request.

**Getting Started:**

1. Fork the project
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

**Areas where I need help:**

- Windows platform testing (I don't have a Windows machine to test on)
- Translation accuracy improvements
- Performance optimizations

## Changelog

- [Changelog](CHANGELOG.md) - Release history and changes

## License

This project is licensed under the GNU Affero General Public License v3.0 - see the [LICENSE](LICENSE.txt) file for
details.

---

**Made
using [Rust](https://github.com/rust-lang/rust), [egui](https://github.com/emilk/egui), [PaddleOCR](https://github.com/zibo-chen/rust-paddle-ocr)
and [CTranslate2](https://github.com/jkawamoto/ctranslate2-rs)**
