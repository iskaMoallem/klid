import { he } from "../../i18n/he";

type ProgressDotsProps = {
  current: number;
  total: number;
};

export function ProgressDots({ current, total }: ProgressDotsProps) {
  return (
    <div className="welcome__dots" role="img" aria-label={he.welcome.progress(current + 1, total)}>
      {Array.from({ length: total }, (_, index) => (
        <span key={index} className={index === current ? "welcome__dot--current" : undefined} />
      ))}
    </div>
  );
}
