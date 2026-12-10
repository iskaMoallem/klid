# 0004. Keyboard layout tables come from Windows

**Status:** Accepted

## Context

Fixing text typed in the wrong layout (`akuo` → `שלום`) needs to know which character each physical key produces in each layout. The obvious approach is a hand-written table from English letters to Hebrew letters. Such a table is a guess about one particular layout: it breaks with other Hebrew or English layouts, with punctuation that moves between layouts, and with characters produced with Shift.

Windows already knows exactly which character every key produces in every installed layout.

## Decision

- The tables are built at runtime from Windows: `platform::windows` reads the installed layouts (`GetKeyboardLayoutList`) and asks `ToUnicodeEx` for the character of every scan code, with and without Shift.
- `domain::layout` holds only pure logic over tables it receives: `KeyboardLayout` maps a key stroke (scan code and Shift) to a character and back, and `LayoutConverter` converts between two layouts.
- The source layout is the one with more characters in the text that belong to it alone. Characters that exist in both layouts, such as spaces and digits, do not vote. With no majority, the text is left unchanged.
- Each character is replaced by the character the same key stroke produces in the other layout. Characters that do not belong to the source layout are kept.
- Tests use small tables defined in the tests, so the logic is tested without Windows.

## Consequences

- Conversion matches the layouts the user actually has installed, including punctuation and Shift.
- There is no table to maintain in the code.
- The platform code must read the layouts without changing the keyboard state of the system, and it reads them once.
