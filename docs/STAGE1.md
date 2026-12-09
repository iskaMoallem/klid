# STAGE 1: מנוע הקיצורים, מקצה לקצה

> הקובץ מיועד ל-Claude Code.
> לפני שמתחילים, העתק את `ARCHITECTURE.md` לתיקייה `docs/`, קרא אותו ופעל לפיו בכל שלב. הוא גובר על כל הוראה אחרת.
> הקובץ הזה הוא הצעה. אם יש דרך טובה יותר, הצע אותה בקצרה לפני הביצוע.
> המשתמשת לומדת Rust. אחרי כל חלק, הסבר לה בעברית בצ'אט, לא בקוד, מה נבנה ולמה.
> אם בדיקה נכשלת, עצור ודווח.

## המטרה

בסוף השלב המשתמשת פותחת את Klid, מוסיפה במסך הקיצורים את Ctrl+Shift+2 עם המייל שלה, והקיצור עובד בכל תוכנה, בעברית ובאנגלית.

השלב מחולק לארבעה חלקים. כל חלק מסתיים ב-`npm run check` שעובר וב-commit משלו.

---

## חלק 0: התאמה לכללים

1. הסר את כל ההערות מכל קובצי הקוד וההגדרות בפרויקט: Rust, TypeScript, CSS, TOML, JSON, `.gitattributes`, `.editorconfig`, `.prettierignore`. אטריביוטים כמו `#![cfg_attr(...)]` נשארים.
2. הוסף ל-`src-tauri/Cargo.toml` את הגדרות ה-lints מתוך ARCHITECTURE.md.
3. הוסף ל-`CLAUDE.md` שורה שמפנה ל-`docs/ARCHITECTURE.md` כמסמך המחייב, ואת הכלל "אין הערות בקוד".
4. צור את `docs/decisions/0001-no-code-comments.md` ואת `docs/decisions/0002-layered-architecture.md`. בכל אחד: הקשר, החלטה, השלכות. עד חצי עמוד.

**בדיקה:** `npm run check` עובר.
**Commit:** `chore: adopt architecture rules and remove comments`

---

## חלק 1א: הליבה, בלי Windows

צור את `domain/`, `services/`, `storage/` ו-`error.rs` לפי ARCHITECTURE.md.

תלויות: `serde`, `serde_json`, `thiserror`, `uuid` (עם `v4` ו-`serde`). לבדיקות: `tempfile`.

**domain**

- `Key`: מספיק בשלב הזה `KeyA` עד `KeyZ`, `Digit0` עד `Digit9`, `F1` עד `F24`. כל מקש מוגדר פעם אחת, וההמרה למחרוזת ובחזרה נגזרת מאותה הגדרה.
- `Modifiers`, `Hotkey`, `Action`, `ShortcutId`, `Shortcut`, `Settings` כמתואר במסמך.
- `Hotkey` נבנה רק דרך פונקציה שמאמתת אותו. אי אפשר ליצור `Hotkey` לא תקין.

**services**

- `ports.rs`: `SettingsStore`, `HotkeyRegistrar`, `TextOutput`.
- `ShortcutService`: `list`, `add`, `update`, `remove`, `set_enabled`, `pause_all`, `resume_all`. בכל שינוי: אימות, רישום, ואז שמירה. אם הרישום נכשל, שום דבר לא נשמר.
- `ActionRunner`: מקבל `ShortcutId` ומבצע את הפעולה שלו.

**storage**

- `JsonSettingsStore` עם כתיבה אטומית, ברירת מחדל כשאין קובץ, וגיבוי כשהקובץ פגום.

**בדיקות.** לכל הפחות:

- פענוח של `Ctrl+Shift+Digit2` והצגה חוזרת שלו
- דחייה של קיצור בלי Ctrl, Alt או Win
- דחייה של קיצור כפול בתוך Klid
- כשהרישום נכשל, ההגדרות לא נשמרות
- `remove` משחרר את הרישום
- `pause_all` ואחריו `resume_all` מחזירים את המצב כפי שהיה
- הגדרות שנשמרו נטענות זהות
- קובץ פגום מגובה, ומוחזרות ברירות מחדל

הבדיקות משתמשות במימושים מזויפים של ה-ports, שמוגדרים בתוך מודול הבדיקות.

**בדיקה:** `npm run check` עובר. אין בחלק הזה קוד Windows או Tauri.
**Commit:** `feat(core): domain model, shortcut service and settings store`

---

## חלק 1ב: Windows, המגש ומחזור החיים

תלויות: `tauri` עם feature `tray-icon`, `tauri-plugin-global-shortcut`, `tauri-plugin-single-instance`, `tauri-plugin-autostart`, `arboard`, ו-`windows` עם `Win32_UI_Input_KeyboardAndMouse`.

**platform::windows**

- `GlobalHotkeyRegistrar` מממש את `HotkeyRegistrar` מעל `tauri-plugin-global-shortcut`. המיפוי מ-`Key` למקש של ה-plugin מוגדר במקום אחד. כשקיצור תפוס, הוא מחזיר `HotkeyTaken`.
- `keyboard.rs`: המתנה לשחרור Ctrl, Shift, Alt ו-Win (עד 2 שניות), ושליחת Ctrl+V ב-`SendInput`.
- `clipboard.rs`: קריאה וכתיבה של טקסט בלוח.
- `ClipboardTextOutput` מממש את `TextOutput`: ממתין לשחרור המקשים, שומר את הלוח, כותב, מדביק, ממתין ומשחזר את הלוח.
- `unsafe` מופיע רק כאן, וכל בלוק כזה נמצא בפונקציה קטנה משלו.

**app**

- `state.rs`: המצב המשותף של האפליקציה, שמחזיק את השירותים.
- `launch.rs`: קביעת מצב ההפעלה, `FirstRun`, `Manual` או `Autostart`, מתוך ההגדרות והארגומנטים.
- `window.rs`: הצגה, הסתרה ופוקוס של החלון. סגירת החלון רק מסתירה אותו.
- `tray.rs`: אייקון ותפריט עם "פתח" ו"יציאה". לחיצה שמאלית פותחת את החלון. בינתיים האייקון הוא ברירת המחדל של Tauri.
- `mod.rs`: יצירת כל המימושים, חיבורם לשירותים, טעינת ההגדרות ורישום הקיצורים בעלייה.

**בדיקה ידנית, לפני שיש ממשק:** הוסף ידנית ל-`settings.json` קיצור אחד, Ctrl+Shift+2 עם טקסט לבדיקה, והפעל את התוכנה.

- [ ] האייקון מופיע במגש, והתפריט עובד
- [ ] Ctrl+Shift+2 מדביק ב-Notepad, בעברית ובאנגלית
- [ ] מה שהיה בלוח לפני ההדבקה נשאר בו
- [ ] סגירת החלון מסתירה אותו, ו"יציאה" סוגרת את התוכנה
- [ ] הפעלה שנייה מציגה את החלון הקיים

**Commit:** `feat(platform): windows hotkeys, clipboard output, tray and lifecycle`

---

## חלק 1ג: מסך הקיצורים

**bindings**

- הוסף את `tauri-specta` (עם `specta`) בגרסה שתואמת ל-Tauri 2. בכל הרצת debug הוא מייצר את `src/bindings.ts` מתוך הפקודות והטיפוסים של Rust.
- אם אין גרסה יציבה שתואמת, עצור והצע חלופה (למשל `ts-rs` יחד עם עטיפה בטוחה לפקודות) לפני שאתה ממשיך.
- החרג את `bindings.ts` מ-ESLint ומ-Prettier.

**commands::shortcuts**

- פקודה אחת לכל פעולה של `ShortcutService`, וגם `list_keys`, שמחזירה לממשק את רשימת המקשים הנתמכים.
- הפקודות דקות: רק קריאה לשירות.

**ממשק**

- תלויות: `@tanstack/react-query`, ו-`vitest` לבדיקות.
- `useShortcuts`: שאילתה של הרשימה ו-mutations שמרעננים אותה.
- `ShortcutsPage` → `ShortcutList` → `ShortcutRow`: שם, הקיצור, תחילת הטקסט, מתג הפעלה, עריכה ומחיקה.
- `ShortcutEditor`: שם, `HotkeyRecorder` ושדה טקסט. השגיאות מוצגות מתוך `he.ts` לפי `kind`.
- `HotkeyRecorder`: קולט `KeyboardEvent.code` ואת מקשי השינוי, קורא ל-`pause_hotkeys` בזמן ההקלטה ול-`resume_hotkeys` בסיום, ומציג את הצירוף בעזרת `formatHotkey`.
- כל הטקסטים בממשק נמצאים ב-`src/i18n/he.ts`. העיצוב בעברית ומימין לשמאל, עם המשתנים מ-`tokens.css`.
- בדיקות Vitest ל-`formatHotkey`.

**בדיקה ידנית:**

- [ ] מחקי את `settings.json` והפעילי. הרשימה ריקה
- [ ] הוסיפי את Ctrl+Shift+2 עם המייל דרך המסך. הקיצור עובד מיד
- [ ] נסי להוסיף את אותו קיצור פעם נוספת. מופיעה שגיאה בעברית
- [ ] נסי קיצור שתפוס על ידי תוכנה אחרת. מופיעה שגיאה מתאימה
- [ ] בזמן הקלטה מחדש של Ctrl+Shift+2, הקיצור לא מדביק
- [ ] כיבוי המתג משבית את הקיצור, והדלקה מחזירה אותו
- [ ] אחרי הפעלה מחדש של התוכנה, הכול נשמר

**Commit:** `feat(ui): shortcuts page with hotkey recorder and generated bindings`

---

## בסוף השלב

- עדכן את `README.md`: סטטוס, ותכונות שכבר עובדות.
- עדכן את `CLAUDE.md` אם השתנה משהו במבנה.
- אל תבצע push בלי אישור מפורש.
