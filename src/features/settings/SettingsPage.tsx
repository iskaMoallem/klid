import { useMutation } from "@tanstack/react-query";

import { commands, type Preferences, type Theme } from "../../bindings";
import { Button } from "../../components/Button";
import { Page } from "../../components/Page";
import { QueryStatus } from "../../components/QueryStatus";
import { type SegmentOption, SegmentedControl } from "../../components/SegmentedControl";
import { Switch } from "../../components/Switch";
import { usePreferences, useSetPreferences } from "../../hooks/usePreferences";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { KeyboardListeningRow } from "./KeyboardListeningRow";
import { SettingRow } from "./SettingRow";
import { SettingsSection } from "./SettingsSection";
import "./SettingsPage.css";

const THEMES: readonly Theme[] = ["system", "light", "dark"];

const themeOptions: readonly SegmentOption<Theme>[] = THEMES.map((theme) => ({
  value: theme,
  label: he.settings.themes[theme],
}));

export function SettingsPage() {
  const preferences = usePreferences();
  const setPreferences = useSetPreferences();
  const openFolder = useMutation({ mutationFn: () => commands.openSettingsFolder() });
  const failed = [setPreferences, openFolder].find((mutation) => mutation.isError);

  function change(update: Partial<Preferences>) {
    if (preferences.data !== undefined) {
      setPreferences.mutate({ ...preferences.data, ...update });
    }
  }

  return (
    <Page title={he.nav.settings}>
      <QueryStatus isPending={preferences.isPending} isError={preferences.isError} />
      {failed !== undefined && (
        <p className="settings-page__error" role="alert">
          {errorMessage(failed.error)}
        </p>
      )}
      {preferences.isSuccess && (
        <>
          <SettingsSection title={he.settings.general}>
            <SettingRow
              label={he.settings.launchAtStartup}
              description={he.settings.launchAtStartupHint}
            >
              <Switch
                label={he.settings.launchAtStartup}
                isChecked={preferences.data.launchAtStartup}
                onChange={(launchAtStartup) => change({ launchAtStartup })}
              />
            </SettingRow>
            <SettingRow
              label={he.settings.notifyOnClose}
              description={he.settings.notifyOnCloseHint}
            >
              <Switch
                label={he.settings.notifyOnClose}
                isChecked={preferences.data.notifyOnClose}
                onChange={(notifyOnClose) => change({ notifyOnClose })}
              />
            </SettingRow>
          </SettingsSection>
          <SettingsSection title={he.settings.appearance}>
            <SettingRow label={he.settings.theme}>
              <SegmentedControl
                label={he.settings.theme}
                options={themeOptions}
                value={preferences.data.theme}
                onChange={(theme) => change({ theme })}
              />
            </SettingRow>
          </SettingsSection>
          <SettingsSection title={he.settings.privacy}>
            <KeyboardListeningRow />
          </SettingsSection>
          <SettingsSection title={he.settings.data}>
            <SettingRow
              label={he.settings.settingsFolder}
              description={he.settings.settingsFolderHint}
            >
              <Button disabled={openFolder.isPending} onClick={() => openFolder.mutate()}>
                {he.settings.open}
              </Button>
            </SettingRow>
          </SettingsSection>
        </>
      )}
    </Page>
  );
}
