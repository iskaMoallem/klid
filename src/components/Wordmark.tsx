import { he } from "../i18n/he";
import "./Wordmark.css";

type WordmarkProps = {
  className?: string;
};

export function Wordmark({ className }: WordmarkProps) {
  const classes = ["wordmark", className].filter(Boolean).join(" ");
  return <span className={classes} role="img" aria-label={he.app.name} />;
}
