import { useState } from "react";

import { he } from "../../i18n/he";
import { FirstShortcutStep } from "./FirstShortcutStep";
import { IntroStep } from "./IntroStep";
import { ProgressDots } from "./ProgressDots";
import { ReadyStep } from "./ReadyStep";
import "./WelcomeScreen.css";

const STEPS = ["intro", "firstShortcut", "ready"] as const;

type Step = (typeof STEPS)[number];

type WelcomeScreenProps = {
  onFinish: () => void;
};

export function WelcomeScreen({ onFinish }: WelcomeScreenProps) {
  const [step, setStep] = useState<Step>("intro");

  return (
    <main className="welcome" aria-label={he.welcome.label}>
      <div className="welcome__step">
        {step === "intro" && <IntroStep onNext={() => setStep("firstShortcut")} />}
        {step === "firstShortcut" && <FirstShortcutStep onNext={() => setStep("ready")} />}
        {step === "ready" && <ReadyStep onFinish={onFinish} />}
      </div>
      <ProgressDots current={STEPS.indexOf(step)} total={STEPS.length} />
    </main>
  );
}
