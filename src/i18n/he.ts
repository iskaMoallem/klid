import type { Action, AppError, Theme } from "../bindings";

type ToolCardText = { badge: string; description: string };

export const he = {
  app: {
    name: "Klid",
  },
  nav: {
    label: "ניווט ראשי",
    shortcuts: "קיצורים",
    tools: "כלים",
    settings: "הגדרות",
    about: "אודות",
  },
  settings: {
    general: "כללי",
    launchAtStartup: "הפעלה עם Windows",
    launchAtStartupHint: "Klid עולה ברקע כשהמחשב נדלק",
    notifyOnClose: "הודעה כשסוגרים את החלון",
    notifyOnCloseHint: "תזכורת ש-Klid ממשיך לפעול במגש",
    appearance: "מראה",
    theme: "ערכת צבע",
    themes: {
      system: "לפי המערכת",
      light: "בהיר",
      dark: "כהה",
    } satisfies Record<Theme, string>,
    data: "נתונים",
    settingsFolder: "תיקיית ההגדרות",
    settingsFolderHint: "שם נשמרים הקיצורים",
    open: "פתיחה",
  },
  about: {
    version: (version: string) => `גרסה ${version}`,
    description: "קיצורי מקלדת להדבקת טקסט, ותיקון טקסט שהוקלד בשפה הלא נכונה.",
    source: "קוד המקור ב-GitHub",
    license: "רישיון MIT",
  },
  query: {
    loading: "טוען…",
    loadFailed: "לא הצלחנו לטעון את הנתונים.",
  },
  shortcuts: {
    add: "קיצור חדש",
    empty: "עדיין אין קיצורים. אפשר להוסיף את הראשון.",
    edit: "עריכה",
    enabled: "פעיל",
    notWorking: (reason: string) => `לא פעיל: ${reason} אפשר לערוך או למחוק.`,
  },
  actions: {
    types: {
      pasteText: "הדבקת טקסט",
      fixLayout: "תיקון שפה",
    } satisfies Record<Exclude<Action["type"], "unsupported">, string>,
    unsupported: "פעולה מגרסה חדשה יותר של Klid",
    pastes: (text: string) => `מדביק: ${text}`,
    fixLayout: "תיקון עברית↔אנגלית",
    switchLanguage: "להחליף גם את שפת המקלדת",
    switchLanguageHint: "אחרי התיקון המקלדת עוברת לשפה של הטקסט",
  },
  tools: {
    note: "פעולות מובנות של Klid. לכל כלי קיצור משלו.",
    notSet: "לא הוגדר צירוף",
    edit: "עריכה",
    cards: {
      fixLayout: {
        badge: "א/a",
        description: "ממיר טקסט מסומן שהוקלד בשפה הלא נכונה: akuo ← שלום",
      },
    } satisfies Record<Exclude<Action["type"], "unsupported" | "pasteText">, ToolCardText>,
  },
  startup: {
    corruptSettings: (backup: string) =>
      `קובץ ההגדרות היה פגום, ולכן Klid התחילה עם הגדרות ריקות. הקובץ הישן נשמר ב-${backup}`,
    newerSettings:
      "קובץ ההגדרות נוצר בגרסה חדשה יותר של Klid. אפשר להשתמש בקיצורים, אבל שינויים לא יישמרו עד שתעדכנו את Klid.",
    dismiss: "הבנתי",
  },
  welcome: {
    label: "מסך פתיחה",
    progress: (step: number, total: number) => `צעד ${step} מתוך ${total}`,
    intro: "ברוכים הבאים. Klid מדביק טקסט שאתם מקלידים שוב ושוב, בצירוף מקשים אחד.",
    start: "בואו נתחיל",
    firstShortcutTitle: "הקיצור הראשון שלכם",
    skip: "דילוג",
    readyTitle: "הכל מוכן",
    readyText: "Klid ממשיך לפעול ברקע גם כשהחלון סגור. אפשר למצוא אותו כאן, ליד השעון:",
    trayLabel: "האייקון של Klid במגש המערכת, ליד השעון",
    finish: "סיום",
  },
  closeNotice: "Klid ממשיך לפעול ברקע. אפשר לפתוח אותו מהאייקון ליד השעון.",
  editor: {
    newTitle: "קיצור חדש",
    editTitle: "עריכת קיצור",
    label: "שם",
    labelPlaceholder: "למשל: כתובת מייל",
    hotkey: "צירוף מקשים",
    text: "הטקסט להדבקה",
    save: "שמירה",
    cancel: "ביטול",
    delete: "מחיקה",
    confirmDelete: (label: string) => `למחוק את הקיצור "${label}"? אי אפשר לבטל את זה.`,
    confirmDeleteAction: "כן, למחוק",
    keep: "לא למחוק",
    missingLabel: "צריך לתת שם לקיצור.",
    missingHotkey: "צריך להקליט צירוף מקשים.",
    missingText: "צריך למלא טקסט להדבקה.",
  },
  recorder: {
    record: "הקלטה",
    rerecord: "הקלטה מחדש",
    listening: "לוחצים עכשיו על הצירוף…",
    empty: "לא נבחר צירוף",
    hint: "צירוף עם Ctrl, Alt או Win, או מקש F13 עד F24 לבד. Esc לביטול.",
    resumeFailed:
      "חלק מהקיצורים לא חזרו לפעול אחרי ההקלטה. כדי להפעיל אותם שוב, צריך לצאת מ-Klid ולפתוח אותה מחדש.",
  },
  errors: {
    InvalidHotkey: "הצירוף לא תקין. צריך לכלול Ctrl, Alt או Win, או מקש F13 עד F24.",
    DuplicateHotkey: "הצירוף הזה כבר משמש קיצור אחר ב-Klid.",
    HotkeyTaken: "הצירוף תפוס על ידי Windows או תוכנה אחרת. כדאי לבחור צירוף אחר.",
    ReservedHotkey:
      "זה צירוף של Windows או של עריכת טקסט, כמו העתקה והדבקה. כדאי להוסיף Shift או Alt, או לבחור צירוף אחר.",
    ShortcutNotFound: "הקיצור לא נמצא. ייתכן שכבר נמחק.",
    UnsupportedAction: "לא נתמך בגרסה הזו.",
    LayoutsUnavailable: "כדי לתקן את השפה צריך להתקין ב-Windows מקלדת עברית ומקלדת אנגלית (ארה״ב).",
    NewerSettings:
      "קובץ ההגדרות שייך לגרסה חדשה יותר של Klid, ולכן אי אפשר לשמור שינויים. כדאי לעדכן את Klid.",
    Storage: "לא הצלחנו לשמור את ההגדרות.",
    Platform: "פעולה של Windows נכשלה.",
    unknown: "אירעה שגיאה לא צפויה.",
  } satisfies Record<AppError["kind"] | "unknown", string>,
} as const;
