import type { Action, AppError } from "../bindings";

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
  query: {
    loading: "טוען…",
    loadFailed: "לא הצלחנו לטעון את הנתונים.",
  },
  shortcuts: {
    add: "קיצור חדש",
    empty: "עדיין אין קיצורים. אפשר להוסיף את הראשון.",
    edit: "עריכה",
    remove: "מחיקה",
    confirmRemove: (label: string) => `למחוק את הקיצור "${label}"?`,
    enabled: "פעיל",
    notWorking: (reason: string) => `לא פועל: ${reason}`,
  },
  actions: {
    types: {
      pasteText: "הדבקת טקסט",
      fixLayout: "תיקון שפה",
    } satisfies Record<Exclude<Action["type"], "unsupported">, string>,
    unsupported: "פעולה מגרסה חדשה יותר של Klid",
    fixLayout: "תיקון עברית↔אנגלית",
    fixLayoutHint:
      "מסמנים טקסט שהוקלד בשפה הלא נכונה, כמו akuo, ולוחצים על הצירוף. הטקסט יתוקן ל-שלום, וגם להפך.",
    switchLanguage: "אחרי התיקון, להחליף גם את שפת המקלדת",
  },
  tools: {
    note: "פעולות מובנות של Klid. לכל כלי קיצור משלו.",
    notSet: "לא הוגדר צירוף",
    editTitle: (name: string) => `הגדרת ${name}`,
  },
  startup: {
    corruptSettings: (backup: string) =>
      `קובץ ההגדרות היה פגום, ולכן Klid התחילה עם הגדרות ריקות. הקובץ הישן נשמר ב-${backup}`,
    newerSettings:
      "קובץ ההגדרות נוצר בגרסה חדשה יותר של Klid. אפשר להשתמש בקיצורים, אבל שינויים לא יישמרו עד שתעדכנו את Klid.",
    dismiss: "הבנתי",
  },
  editor: {
    newTitle: "קיצור חדש",
    editTitle: "עריכת קיצור",
    label: "שם",
    labelPlaceholder: "למשל: כתובת מייל",
    hotkey: "צירוף מקשים",
    text: "טקסט להדבקה",
    save: "שמירה",
    cancel: "ביטול",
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
