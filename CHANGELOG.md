# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned

- Windows and Linux support
- Auto-update functionality
- In-app settings dialog improvements
- Performance optimizations
- Additional language support

## [1.0.0-beta.2] - 2026-12-XX

### Added

- CJK character support
- Redesigned application UI
- Automatic application update checks
- Windows support
- Full-screen translation with floating labels over each detected text region
- Automatic text resizing to better match the original text size

### Changed

- Replaced Tauri with egui for the UI
- Switched to local translation using CTranslate2
- Upgraded OCR to the latest version of PaddleOCR
- Source and target languages must now both be specified

### Fixed

- Improved handling of paragraphs and line breaks
- Updated README
- Improved translation performance

### Removed

- Text alignment options
- Google Translate API integration
- Configurable capture interval

## [1.0.0-beta.1] - 2024-08-29

### Added

- Real-time OCR translation with ONNX Runtime
- Multi-monitor support for macOS
- Customizable capture regions with drag selection
- Always-on-top overlay window with translated text
- Configurable capture intervals (1-60 seconds)
- Text styling options (font size, color, alignment)
- Background effects with blur and custom colors
- Support for 17+ languages (primarily Latin alphabet)
- Smart text detection to reduce API calls
- Google Translate API integration
- System tray integration
- Privacy-focused local OCR processing
- RGB color picker for text and background
- 9 position text alignment options
- macOS native permissions handling
- Optimized performance (~80 MB RAM usage)

### Documentation

- Comprehensive README with installation instructions
- Configuration options documentation
- Privacy and security information
- Building from source guide
- Usage instructions

[Unreleased]: https://github.com/Xylobyte/transcendia/compare/v1.0.0-beta.1...HEAD
[1.0.0-beta.2]: https://github.com/Xylobyte/transcendia/releases/tag/v1.0.0-beta.2
[1.0.0-beta.1]: https://github.com/Xylobyte/transcendia/releases/tag/v1.0.0-beta.1
