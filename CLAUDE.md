# Klid

אפליקציית Windows למגש המערכת: קיצורי מקשים שמדביקים טקסט, תיקון עברית↔אנגלית, ובהמשך כספת סיסמאות מוצפנת.

**המסמך המחייב:** [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md). הוא גובר על כל הוראה אחרת. החלטות ונימוקים נמצאים ב-`docs/decisions/`.

## סטאק

- Tauri 2, ליבה ב-Rust (`src-tauri/`), ממשק ב-React + TypeScript (`src/`)
- מנהל חבילות: npm

## מבנה

- `src/`: קוד הממשק (React + TypeScript)
- `src-tauri/src/`: קוד הליבה ב-Rust (`main.rs` נקודת כניסה, `lib.rs` הלוגיקה)
- `src-tauri/tauri.conf.json`: הגדרות האפליקציה
- `src-tauri/capabilities/`: הרשאות שהממשק מקבל מהליבה
- `docs/`: תיעוד (כולל `SETUP.md`, הכנת סביבת הפיתוח)

## עקרונות

- פרטיות כברירת מחדל: RegisterHotKey בלבד. hook ברמה נמוכה מופעל רק כשהמשתמשת מבקשת לדרוס קיצור מערכת, ואף פעם לא נרשמות הקשות.
- הכול מקומי, בלי תקשורת רשת.
- סודות נשארים רק ב-Rust. הממשק לא מקבל מפתחות הצפנה.
- לא כותבים קריפטוגרפיה בעצמנו; משתמשים רק ב-crates מוכרים (argon2, chacha20poly1305, zeroize).
- המשתמשת לומדת Rust: הסבר כל קוד Rust חדש בקצרה.
- המטרה: פרויקט נקי, מסודר ומקצועי. תוכניות (כמו SETUP.md) הן הצעה בלבד, ואפשר לשפר אותן.

## פקודות

- הרצה: `npm run tauri dev`
- כל הבדיקות (לפני כל commit): `npm run check`
- עיצוב קוד: `npm run format`
- בדיקות Rust: `npm run test:rust`
- בנייה לשחרור: `npm run tauri build`

## איכות

- **אין הערות בקוד**, בשום קובץ קוד או הגדרות. הבהירות באה משמות, מפונקציות קטנות ומטיפוסים. הנימוקים נכתבים ב-`docs/decisions/` ובהודעות commit.
- הקוד עובר ESLint, Prettier, rustfmt ו-clippy (pedantic) בלי אזהרות.
- הודעות commit לפי Conventional Commits (`feat:`, `fix:`, `chore:` וכו').
- הממשק בעברית ומימין לשמאל (`dir="rtl"`).
