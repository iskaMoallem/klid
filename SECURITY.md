# Security policy

## Reporting a problem

Please report security problems privately, not in a public issue. Use GitHub's private vulnerability reporting: on the repository page, open **Security** and choose **Report a vulnerability**.

Include the Klid version (shown on the About page), your Windows version, and the steps that show the problem. You will get an answer within a week.

## What counts as a security problem

Klid handles key presses and the clipboard, so it promises a few things. Breaking any of them is a security problem:

- **Key presses are never recorded.** Klid listens to the whole keyboard only while a shortcut replaces a Windows shortcut, or while you record a shortcut. It never stores, logs or sends a key press.
- **The clipboard is not exposed.** What you copied is put back after an action and is not written anywhere else. Text Klid pastes is kept out of the Windows clipboard history.
- **Nothing leaves the computer.** Klid makes no network connections.
- **The settings file cannot make Klid do more than paste text or fix a layout.** A crafted settings file must not run programs or code.
- **Secrets stay in the Rust core,** and encryption keys never reach the window (this applies to the password vault, when it is added).

Problems in the installer, such as running with more rights than needed, also count.

## What does not

A shortcut that does not fire, a wrong layout conversion, or a display problem is a bug. Report it with the bug report template.
