const HOTKEY_SEPARATOR = "+";
const LETTER_PREFIX = "Key";
const DIGIT_PREFIX = "Digit";

export function formatKey(code: string): string {
  if (code.startsWith(LETTER_PREFIX)) {
    return code.slice(LETTER_PREFIX.length);
  }
  if (code.startsWith(DIGIT_PREFIX)) {
    return code.slice(DIGIT_PREFIX.length);
  }
  return code;
}

export function hotkeyParts(hotkey: string): string[] {
  const parts = hotkey.split(HOTKEY_SEPARATOR);
  const key = parts.pop() ?? "";
  return [...parts, formatKey(key)];
}
