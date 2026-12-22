import { he } from "../i18n/he";
import "./QueryStatus.css";

type QueryStatusProps = {
  isPending: boolean;
  isError: boolean;
};

export function QueryStatus({ isPending, isError }: QueryStatusProps) {
  if (isPending) {
    return <p className="query-status">{he.query.loading}</p>;
  }
  if (isError) {
    return (
      <p className="query-status" role="alert">
        {he.query.loadFailed}
      </p>
    );
  }
  return null;
}
