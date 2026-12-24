# Klid

אפליקציית Windows למגש המערכת: קיצורי מקשים שמדביקים טקסט, תיקון עברית↔אנגלית, ובהמשך כספת סיסמאות מוצפנת.

**המסמך המחייב:** [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md). הוא גובר על כל הוראה אחרת. החלטות ונימוקים נמצאים ב-`docs/decisions/`.

## סטאק

- Tauri 2, ליבה ב-Rust (`src-tauri/`), ממשק ב-React + TypeScript (`src/`)
- מנהל חבילות: npm

## מבנה

- `src/`: קוד הממשק (React + TypeScript). `src/bindings.ts` נוצר אוטומטית מ-Rust בכל הרצת debug, ואסור לערוך אותו ידנית
- `src-tauri/src/`: קוד הליבה ב-Rust, בשכבות `domain`, `services`, `storage`, `platform`, `commands` ו-`app`. הפירוט נמצא ב-ARCHITECTURE.md
- `src-tauri/tauri.conf.json`: הגדרות האפליקציה
- `src-tauri/capabilities/`: הרשאות שהממשק מקבל מהליבה
- `docs/`: תיעוד (כולל `SETUP.md`, הכנת סביבת הפיתוח)

## עקרונות

- פרטיות כברירת מחדל: RegisterHotKey בלבד. hook ברמה נמוכה מופעל רק כשהמשתמשת מבקשת לדרוס קיצור מערכת, או בזמן שהיא מקליטה קיצור, ואף פעם לא נרשמות הקשות.
- הכול מקומי, בלי תקשורת רשת.
- סודות נשארים רק ב-Rust. הממשק לא מקבל מפתחות הצפנה.
- לא כותבים קריפטוגרפיה בעצמנו; משתמשים רק ב-crates מוכרים (argon2, chacha20poly1305, zeroize).
- המשתמשת לומדת Rust: הסבר כל קוד Rust חדש בקצרה.
- המטרה: פרויקט נקי, מסודר ומקצועי. תוכניות (כמו SETUP.md) הן הצעה בלבד, ואפשר לשפר אותן.

## פקודות

- הרצה: `npm run tauri dev`
- כל הבדיקות (לפני כל commit): `npm run check`
- עיצוב קוד: `npm run format`
- בדיקות ממשק: `npm run test`
- בדיקות Rust: `npm run test:rust`
- בנייה לשחרור: `npm run tauri build`

## איכות

- **אין הערות בקוד**, בשום קובץ קוד או הגדרות. הבהירות באה משמות, מפונקציות קטנות ומטיפוסים. הנימוקים נכתבים ב-`docs/decisions/` ובהודעות commit.
- הקוד עובר ESLint, Prettier, rustfmt ו-clippy (pedantic) בלי אזהרות.
- הודעות commit לפי Conventional Commits (`feat:`, `fix:`, `chore:` וכו').
- הממשק בעברית ומימין לשמאל (`dir="rtl"`).

## זרימת עבודה

- כל שלב או שינוי נבנה ב-branch משלו (`feat/<שם>`, `fix/<שם>`, `docs/<שם>`), ונפתח עבורו PR.
- PR ממוזג ל-`main` רק אחרי שה-CI עובר והמשתמשת מאשרת. הריפו פרטי, ולכן GitHub לא אוכף את הכלל הזה, ושומרים עליו ידנית.
- push, יצירת PR, מיזוג ושינוי הגדרות ב-GitHub נעשים רק אחרי אישור מפורש של המשתמשת.
- גרסאות הכלים קבועות: Rust ב-`rust-toolchain.toml`, ו-Node ב-`.nvmrc`.
- שחרור גרסה: לפי [`docs/RELEASING.md`](docs/RELEASING.md).

## מתי שינוי גמור

- `npm run check` עובר.
- יש בדיקות לכל התנהגות חדשה.
- אם התקבלה החלטה, יש עליה ADR ב-`docs/decisions/`.
- אם המבנה השתנה, `docs/ARCHITECTURE.md` מעודכן.
- השינוי נבדק ידנית, ורשום ב-PR מה נבדק.
