# Changelog

All notable changes to Klid are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.0]

The first release.

### Added

- **Text shortcuts.** Save text and paste it into any program with a keyboard shortcut of your choice.
- **Fix text typed in the wrong language.** Select text you typed with the wrong keyboard (`akuo` instead of `שלום`) and press a shortcut to convert it, Hebrew to English or back. Klid can also switch the keyboard to the right language.
- **Your clipboard stays yours.** After pasting or fixing text, Klid puts back whatever you had copied before, including pictures, formatted text and files. What Klid pastes does not appear in the Windows clipboard history.
- **Clear warnings about shortcuts.** A shortcut that another program already uses, that you already assigned, or that Windows needs for editing (such as `Ctrl+C`) is refused with an explanation.
- **Replace a Windows shortcut, if you ask to.** Shortcuts such as `Win+V` or `Win+E` can run a Klid shortcut instead. Klid asks before doing so, and the settings page shows when it is listening to the keyboard and which shortcuts need it.
- **A full Hebrew window.** Pages for shortcuts, tools, settings and about, with a shared editor for adding and changing shortcuts.
- **Settings:** start with Windows, a reminder when the window is closed, light, dark or system colours, and a button that opens the folder where your shortcuts are saved.
- **A welcome screen** on first launch that explains how Klid works.
- **Runs quietly from the system tray,** with an icon that matches a light or dark taskbar. Only one copy of Klid runs at a time.
- **Safe settings.** Settings are saved without risk of a half-written file, and a damaged file is set aside instead of deleted. Settings from a newer version of Klid are opened read only, so nothing in them is lost.
