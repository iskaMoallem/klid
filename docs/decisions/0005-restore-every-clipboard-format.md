# 0005. Restore every clipboard format after an action

**Status:** Accepted

## Context

Pasting a snippet and fixing the layout both go through the clipboard: Klid writes its text there and sends `Ctrl+V`, or sends `Ctrl+C` and reads the selection. Whatever the user had copied before must come back afterwards.

`arboard`, which Klid uses to read and write text, only knows plain text and images. Restoring through it would still lose formatted text from Word, HTML from a browser, and files copied in Explorer. These are exactly what a user is likely to have on the clipboard while typing.

## Decision

- `platform::windows::clipboard_snapshot` saves the clipboard with Win32 calls before an action, and restores it when the snapshot is dropped, so it is restored even when the action fails.
- It copies the bytes of every format that is stored in global memory, which covers text, formatted text, HTML, images (`CF_DIB`) and file lists.
- It skips formats that are GDI handles rather than memory (`CF_BITMAP`, `CF_ENHMETAFILE`, `CF_PALETTE` and similar) and private formats, which cannot be copied safely. Windows recreates `CF_BITMAP` from `CF_DIB` on its own.
- The restored content is marked so that Windows clipboard history and cloud clipboard do not record it again.
- A format that fails to restore is skipped and the rest are still restored. If any format failed, one error is reported at the end.
- If the clipboard cannot be opened, the action stops before changing anything.
- Plain text is still read and written with `arboard`.

## Consequences

- The user's clipboard comes back as it was, including images, formatting and files.
- The unsafe code is confined to one small module.
- Vector images copied only as an enhanced metafile (rare, mostly from Office) are not restored.
- Every action copies the whole clipboard, which is slower when it holds a very large image.

## Known limitations

- Programs that prepare clipboard content only on request (delayed rendering), such as Excel, are asked to render every format when the snapshot is taken. This can make the action noticeably slower.
- After a restore the content belongs to Klid, not to the program it came from. Pasting it back inside Excel therefore pastes values, not formulas, because Excel recognises its own copy only while it still owns the clipboard.
