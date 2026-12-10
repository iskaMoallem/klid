# GITHUB: ריפו, CI וזרימת עבודה

> הקובץ מיועד ל-Claude Code. פעל לפי `docs/ARCHITECTURE.md`.
> הקובץ הוא הצעה. אם יש דרך טובה יותר, הצע אותה בקצרה לפני הביצוע.
> צעדים שמשנים משהו מחוץ למחשב (יצירת ריפו, push, הגדרות ב-GitHub) מבוצעים רק אחרי אישור מפורש של המשתמשת.

## המטרה

- הקוד נמצא ב-GitHub, עם היסטוריה מסודרת.
- כל push ו-PR מריצים את `npm run check` על Windows, וסימון ירוק או אדום מופיע ליד כל commit.
- מעכשיו כל שלב נבנה ב-branch משלו ונכנס ל-`main` דרך PR, ורק כשה-CI עובר.

---

## שלב 1: GitHub CLI

```powershell
gh --version
```

אם `gh` לא מותקן:

```powershell
winget install --id GitHub.cli --source winget
```

ההתחברות נעשית על ידי המשתמשת בלבד, כי היא דורשת אישור בדפדפן:

```powershell
gh auth login
```

בקש ממנה להריץ את הפקודה, וחכה עד ש-`gh auth status` מחזיר שהיא מחוברת.

---

## שלב 2: קיבוע גרסאות הכלים

כדי שה-CI והמחשב ירוצו על אותן גרסאות:

- `rust-toolchain.toml` בשורש הפרויקט: `channel` לפי הגרסה המותקנת (`rustc --version`), ו-`components = ["clippy", "rustfmt"]`.
- `.nvmrc` עם גרסת ה-Node הראשית המותקנת.
- ב-`package.json`: `"engines": { "node": ">=<אותה גרסה>" }`.

**בדיקה:** `npm run check` עובר.

---

## שלב 3: רישיון

שאל את המשתמשת איזה רישיון היא רוצה. ההמלצה היא MIT: הוא נפוץ, קצר ומתאים לתיק עבודות. צור `LICENSE` עם השם שלה והשנה, ועדכן את השדה `license` ב-`package.json` וב-`src-tauri/Cargo.toml`.

---

## שלב 4: ה-workflow של CI

צור `.github/workflows/check.yml`:

- **טריגרים:** `push` ל-`main`, וכל `pull_request`.
- **`concurrency`:** הרצה חדשה על אותו branch מבטלת הרצה קודמת שעוד רצה.
- **`permissions`:** `contents: read` בלבד.
- **Job אחד** על `windows-latest`, עם השלבים:
  1. `actions/checkout`
  2. `actions/setup-node`, עם `node-version-file: .nvmrc` ו-`cache: npm`
  3. התקנת Rust לפי `rust-toolchain.toml` (למשל `dtolnay/rust-toolchain`)
  4. `Swatinem/rust-cache`, עם `workspaces: src-tauri`
  5. `npm ci`
  6. `npm run check`
- כל action מקובע לגרסה ראשית (`@v4` וכדומה).

אם יש כלי שבודק קובצי workflow (למשל `actionlint`), הרץ אותו. אם אין, ודא שהקובץ הוא YAML תקין.

**Commit:** `ci: run all checks on windows for every push and pull request`

---

## שלב 5: Dependabot

צור `.github/dependabot.yml` עם עדכונים שבועיים ל-`npm`, ל-`cargo` (`directory: /src-tauri`) ול-`github-actions`.

ב-cargo, הוסף `ignore` ל-`specta`, `specta-typescript`, `tauri-specta` ו-`tauri-specta-macros`. הגרסאות שלהם נעולות בכוונה (החלטה 0003), והשדרוג שלהם נעשה ידנית.

**Commit:** `chore: add dependabot configuration`

---

## שלב 6: יצירת הריפו ו-push

שאל את המשתמשת:

- האם הריפו **ציבורי** (מומלץ לתיק עבודות) או פרטי.
- איזה תיאור קצר לשים בו. הצע את התיאור הזה: `Private-by-default Windows tray utility for global text hotkeys and Hebrew↔English layout fixing. Rust + Tauri + React.`

אחרי האישור:

```powershell
gh repo create klid --<public|private> --source . --remote origin --description "<התיאור>" --push
gh repo edit --add-topic rust,tauri,react,typescript,windows,hotkeys,privacy,desktop-app
```

**בדיקה:** ה-workflow רץ ב-GitHub ועובר: `gh run watch`. אם הוא נכשל, תקן, ושמור ב-commit נפרד.

---

## שלב 7: הגנה על main

אחרי שה-CI עבר פעם אחת, הצע למשתמשת להגן על `main`: מיזוג רק דרך PR, ורק כשבדיקת ה-CI עוברת. בצע רק אחרי אישור, עם `gh api` או דרך ההגדרות של הריפו.

---

## שלב 8: README

- הוסף בראש ה-README תג של סטטוס ה-CI.
- הוסף פרק **Contributing** קצר: branch לכל שינוי, `npm run check` לפני commit, Conventional Commits, ו-PR שעובר CI.

**Commit:** `docs: add ci badge and contribution workflow`

הכנס את השינוי הזה דרך branch ו-PR, כבדיקה ראשונה של זרימת העבודה.

---

## בסוף

עדכן את `CLAUDE.md`: מעכשיו כל שלב נבנה ב-branch בשם `feat/<שם>`, ונפתח עבורו PR. ה-PR ממוזג רק אחרי שה-CI עובר והמשתמשת מאשרת.
