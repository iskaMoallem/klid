# SETUP: הכנת סביבת הפיתוח ופתיחת הפרויקט

> הקובץ מיועד ל-Claude Code. בצע את השלבים לפי הסדר, ובסוף כל שלב הרץ את פקודת הבדיקה שלו.
> אם בדיקה נכשלת, עצור ודווח למשתמשת עם הודעת השגיאה המלאה. אל תמשיך לשלב הבא.
>
> **הקובץ הוא הצעה ולא חוזה.** אפשר לשנות, לשפר ולהחליף כל שלב, פקודה או מבנה אם יש דרך טובה יותר. במקרה כזה מסבירים בקצרה למה.
> המטרה: פרויקט מסודר, נקי ומקצועי מאוד, ברמה שאפשר להציג בגאווה.

## הקשר

- **מערכת הפעלה:** Windows
- **הפרויקט:** אפליקציית Windows למגש המערכת. היא מדביקה טקסטים בעזרת קיצורי מקשים, מתקנת טקסט שהוקלד בשפה הלא נכונה (עברית↔אנגלית), ובהמשך תכלול כספת סיסמאות מוצפנת.
- **הסטאק:** Tauri 2 + Rust (ליבה) + React + TypeScript (ממשק)
- **מנהל חבילות:** npm
- **עורך:** VS Code כבר מותקן
- **שם הפרויקט:** `klid`

## כללים

- התקנות שדורשות אישור מנהל יציגו חלון UAC במחשב. הודע למשתמשת שעליה לאשר אותו.
- אחרי התקנת Rust או Node, ייתכן שה-PATH במסוף הנוכחי לא מתעדכן. במקרה כזה פתח מסוף חדש, או השתמש בנתיב המלא: `%USERPROFILE%\.cargo\bin\cargo.exe`.
- אם רכיב כבר מותקן, דלג על ההתקנה שלו והרץ רק את הבדיקה.

---

## שלב 0: זיהוי ארכיטקטורת המעבד

```powershell
$env:PROCESSOR_ARCHITECTURE
```

- `AMD64`: מחשב רגיל (x64).
- `ARM64`: מחשב עם מעבד Snapdragon. זה נפוץ במחשבים עם מקש Copilot. הכלים צריכים להתאים לארכיטקטורה הזו.

דווח למשתמשת מה התקבל.

---

## שלב 1: Microsoft C++ Build Tools

Rust צריך את הכלים האלה כדי לקמפל ב-Windows.

**דרך מועדפת: winget**

```powershell
winget search Microsoft.VisualStudio BuildTools
```

בחר את הגרסה העדכנית ביותר של BuildTools והתקן אותה עם רכיבי C++:

```powershell
winget install --id <ID-מהחיפוש> --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

**דרך חלופית, ידנית:** אם winget לא זמין או נכשל, בקש מהמשתמשת להוריד את Build Tools מהכתובת
https://visualstudio.microsoft.com/visual-cpp-build-tools/
ולסמן בהתקנה **Desktop development with C++**.

**בדיקה:** ודא שקיימת תיקייה כזו:
`C:\Program Files (x86)\Microsoft Visual Studio\<גרסה>\BuildTools\VC\Tools\MSVC`
(בחלק מהגרסאות הנתיב מתחת ל-`C:\Program Files\Microsoft Visual Studio\`).

---

## שלב 2: Rust

```powershell
winget install --id Rustlang.Rustup
```

אם winget נכשל, בקש מהמשתמשת להוריד את `rustup-init.exe` מ-https://www.rust-lang.org/tools/install: ‏x64 או ARM64 לפי שלב 0. בהרצה בוחרים באפשרות 1, ברירת המחדל.

**בדיקה** (במסוף חדש):

```powershell
rustc --version
cargo --version
rustup show
```

ב-`rustup show`, ה-toolchain צריך להסתיים ב-`-pc-windows-msvc`.

---

## שלב 3: Node.js

```powershell
node -v
```

אם Node לא מותקן, או שהגרסה ישנה מ-20:

```powershell
winget install --id OpenJS.NodeJS.LTS
```

**בדיקה:**

```powershell
node -v
npm -v
```

---

## שלב 4: תוספים ל-VS Code

```powershell
code --install-extension rust-lang.rust-analyzer
code --install-extension tauri-apps.tauri-vscode
```

**בדיקה:**

```powershell
code --list-extensions
```

---

## שלב 5: יצירת הפרויקט

בתיקייה שהמשתמשת בחרה, הרץ:

```powershell
npm create tauri-app@latest klid -- --template react-ts --manager npm --identifier com.klid.app --yes
```

אם הדגלים לא נתמכים, הרץ `npm create tauri-app@latest` ובחר בשאלות:

| שאלה              | תשובה                   |
| ----------------- | ----------------------- |
| Project name      | `klid`                  |
| Identifier        | `com.klid.app`          |
| Frontend language | TypeScript / JavaScript |
| Package manager   | npm                     |
| UI template       | React                   |
| UI flavor         | TypeScript              |

לאחר מכן:

```powershell
cd klid
npm install
```

---

## שלב 6: הרצה ראשונה

```powershell
npm run tauri dev
```

ההרצה הראשונה מקמפלת הרבה ספריות ויכולה לקחת כמה דקות.

**בדיקה:** נפתח חלון עם הלוגו של Tauri. בקש מהמשתמשת לאשר שהיא רואה אותו, ואז סגור את התהליך.

---

## שלב 7: Git

```powershell
git init
git add .
git commit -m "Initial Tauri + React + TypeScript project"
```

אל תיצור ריפו ב-GitHub ואל תבצע push בלי אישור מפורש מהמשתמשת.

---

## שלב 8: קובץ CLAUDE.md

צור קובץ `CLAUDE.md` בשורש הפרויקט עם התוכן הבא:

```markdown
# Klid

אפליקציית Windows למגש המערכת: קיצורי מקשים שמדביקים טקסט, תיקון עברית↔אנגלית, ובהמשך כספת סיסמאות מוצפנת.

## סטאק

- Tauri 2, ליבה ב-Rust (src-tauri/), ממשק ב-React + TypeScript (src/)

## עקרונות

- פרטיות כברירת מחדל: RegisterHotKey בלבד. hook ברמה נמוכה מופעל רק כשהמשתמשת מבקשת לדרוס קיצור מערכת, ואף פעם לא נרשמות הקשות.
- הכול מקומי, בלי תקשורת רשת.
- סודות נשארים רק ב-Rust. הממשק לא מקבל מפתחות הצפנה.
- לא כותבים קריפטוגרפיה בעצמנו; משתמשים רק ב-crates מוכרים (argon2, chacha20poly1305, zeroize).
- המשתמשת לומדת Rust: הסבר כל קוד Rust חדש בקצרה.

## פקודות

- הרצה: npm run tauri dev
- בדיקות Rust: cd src-tauri && cargo test
```

---

## רשימת בדיקה

- [ ] ארכיטקטורת המעבד זוהתה
- [ ] Build Tools מותקן
- [ ] `rustc --version` מחזיר מספר גרסה, וה-toolchain הוא msvc
- [ ] `node -v` מחזיר גרסה 20 ומעלה
- [ ] התוסף rust-analyzer מותקן
- [ ] הפרויקט נוצר
- [ ] `npm run tauri dev` פותח חלון
- [ ] commit ראשון בוצע
- [ ] קובץ CLAUDE.md נוצר
