import { Button } from "../../components/Button";
import { Switch } from "../../components/Switch";
import { usePreferences, useSetPreferences } from "../../hooks/usePreferences";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { TrayIllustration } from "./TrayIllustration";

type ReadyStepProps = {
  onFinish: () => void;
};

export function ReadyStep({ onFinish }: ReadyStepProps) {
  const preferences = usePreferences();
  const setPreferences = useSetPreferences();

  function finish() {
    if (preferences.data !== undefined) {
      setPreferences.mutate(
        { ...preferences.data, onboardingCompleted: true },
        { onSuccess: onFinish },
      );
    }
  }

  return (
    <section className="welcome__center">
      <h1 className="welcome__title">{he.welcome.readyTitle}</h1>
      <p className="welcome__text">{he.welcome.readyText}</p>
      <TrayIllustration />
      {preferences.isSuccess && (
        <label className="welcome__setting">
          <Switch
            label={he.settings.launchAtStartup}
            isChecked={preferences.data.launchAtStartup}
            onChange={(launchAtStartup) =>
              setPreferences.mutate({ ...preferences.data, launchAtStartup })
            }
          />
          {he.settings.launchAtStartup}
        </label>
      )}
      {setPreferences.isError && (
        <p className="welcome__error" role="alert">
          {errorMessage(setPreferences.error)}
        </p>
      )}
      <Button
        variant="primary"
        disabled={!preferences.isSuccess || setPreferences.isPending}
        onClick={finish}
      >
        {he.welcome.finish}
      </Button>
    </section>
  );
}
